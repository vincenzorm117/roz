#!/usr/bin/env bash
# Points the Homebrew formula at a release: rewrites each architecture's url
# and the sha256 on the line after it.
#
# Usage: update-formula.sh <formula> <tag> <dist dir>
#   <formula>   path to Formula/roz.rb
#   <tag>       the release tag, such as v1.2.3
#   <dist dir>  folder with roz-<version>-macos-<arch>.tar.gz.sha256 files
set -euo pipefail

formula="$1"
tag="$2"
dist="$3"

# [Step] The version is the tag without its leading "v", as in the archive names
version="${tag#v}"

# [Step] Rewrite the url and sha256 for each architecture
for arch in arm64 x86_64; do
  sha="$(cut -d ' ' -f 1 "$dist/roz-${version}-macos-${arch}.tar.gz.sha256")"

  # [Case] A checksum that isn't 64 hex digits means the wrong file was read; stop
  if [[ ! "$sha" =~ ^[0-9a-f]{64}$ ]]; then
    echo "update-formula: bad sha256 for $arch: '$sha'" >&2
    exit 1
  fi

  # [Step] Replace the release in this architecture's url and the checksum on the next line
  TAG="$tag" VERSION="$version" ARCH="$arch" SHA="$sha" perl -0pi -e '
    my $n = s{(url "https://github\.com/[^/]+/[^/]+/releases/download/)[^/"]+/roz-[^"]+-macos-\Q$ENV{ARCH}\E\.tar\.gz("\s*\n\s*sha256 ")[0-9a-f]+"}
             {$1$ENV{TAG}/roz-$ENV{VERSION}-macos-$ENV{ARCH}.tar.gz$2$ENV{SHA}"};
    die "update-formula: no url and sha256 for $ENV{ARCH} in the formula\n" unless $n == 1;
  ' "$formula"
done
