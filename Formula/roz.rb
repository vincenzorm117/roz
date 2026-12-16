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
    url "https://github.com/vincenzorm117/roz/releases/download/v1.2.0/roz-1.2.0-macos-arm64.tar.gz"
    sha256 "82e1301d63fbb10f41e57e776cb6381413489e5dd8ce69491882b9a64a8542c0"
  else
    url "https://github.com/vincenzorm117/roz/releases/download/v1.2.0/roz-1.2.0-macos-x86_64.tar.gz"
    sha256 "82f4317dd3b364352e6205920d5aac72f4345d41746940a78ab953bf1b514c0a"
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
