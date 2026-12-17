#!/usr/bin/env bash
# Prints the tag that follows a release tag, bumped by major, minor or patch.
#
# Usage: next-version.sh <latest tag> <bump>
#   <latest tag>  the newest release tag, such as v1.2.1, or "" if there is none
#   <bump>        major, minor or patch
#
# Examples: v1.2.1 major -> v2.0.0, v1.2.1 minor -> v1.3.0, v1.2.1 patch -> v1.2.2
set -euo pipefail

latest="$1"
bump="$2"

# [Case] With no release yet, count up from v0.0.0
if [[ -z "$latest" ]]; then
  latest="v0.0.0"
fi

# [Case] A tag that isn't vMAJOR.MINOR.PATCH can't be bumped; stop
if [[ ! "$latest" =~ ^v([0-9]+)\.([0-9]+)\.([0-9]+)$ ]]; then
  echo "next-version: '$latest' isn't a tag like v1.2.3" >&2
  exit 1
fi

# [Step] Split the tag into its three numbers
major="${BASH_REMATCH[1]}"
minor="${BASH_REMATCH[2]}"
patch="${BASH_REMATCH[3]}"

# [Step] Bump the chosen number and reset the ones after it
case "$bump" in
  major)
    # [Case] major: v1.2.1 -> v2.0.0
    major=$((major + 1)); minor=0; patch=0
    ;;
  minor)
    # [Case] minor: v1.2.1 -> v1.3.0
    minor=$((minor + 1)); patch=0
    ;;
  patch)
    # [Case] patch: v1.2.1 -> v1.2.2
    patch=$((patch + 1))
    ;;
  *)
    # [Case] Anything else is a mistake in the caller; stop
    echo "next-version: bump must be major, minor or patch, not '$bump'" >&2
    exit 1
    ;;
esac

echo "v$major.$minor.$patch"
