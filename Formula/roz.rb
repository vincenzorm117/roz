# Homebrew formula for roz. This repo doubles as its own tap:
#
#   brew tap vincenzorm117/roz https://github.com/vincenzorm117/roz
#   brew install roz
#
# It installs the prebuilt binary from a GitHub release. The release job in
# .github/workflows/build.yml rewrites the URLs and checksums below
# on every release tag, so don't edit them by hand.
class Roz < Formula
  desc "Work with Finder tags from the terminal"
  homepage "https://github.com/vincenzorm117/roz"

  if Hardware::CPU.arm?
    url "https://github.com/vincenzorm117/roz/releases/download/v1.0.0/roz-1.0.0-macos-arm64.tar.gz"
    sha256 "e416e25153fc2a012064b4aa50c7c94b3a14aec7400c5443f666b87eec65f536"
  else
    url "https://github.com/vincenzorm117/roz/releases/download/v1.0.0/roz-1.0.0-macos-x86_64.tar.gz"
    sha256 "4fae285356834ce48931bcbc4d0ceee3e16ebad12d07d7ff560e4c8892ec5c85"
  end

  depends_on macos: :ventura

  def install
    bin.install "roz"
    # Archives from v1.0.0 and earlier don't include the zsh completion
    zsh_completion.install "_roz" if File.exist?("_roz")
  end

  test do
    assert_equal version.to_s, shell_output("#{bin}/roz version").strip
  end
end
