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
    url "https://github.com/vincenzorm117/roz/releases/download/v1.3.0/roz-1.3.0-macos-arm64.tar.gz"
    sha256 "7406c56f4338899c49a7f1f743e824803da860b78b4b69eb3af5f8f91617cb94"
  else
    url "https://github.com/vincenzorm117/roz/releases/download/v1.3.0/roz-1.3.0-macos-x86_64.tar.gz"
    sha256 "f1bd15be645f52e3da1fabb82655ddaf15b80eac8ec9988ef09adae67859e88f"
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
