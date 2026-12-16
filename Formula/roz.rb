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
    url "https://github.com/vincenzorm117/roz/releases/download/v1.1.0/roz-1.1.0-macos-arm64.tar.gz"
    sha256 "892c730d29f7136507942381b5d260cec51b73f947ad44787d9c8a4aeeb6ade7"
  else
    url "https://github.com/vincenzorm117/roz/releases/download/v1.1.0/roz-1.1.0-macos-x86_64.tar.gz"
    sha256 "680c17bf834c3de24c4d3b392bb753dff111553f9fc03ef824f74497f7b4cc69"
  end

  depends_on macos: :ventura

  def install
    bin.install "roz"
  end

  test do
    assert_equal version.to_s, shell_output("#{bin}/roz version").strip
  end
end
