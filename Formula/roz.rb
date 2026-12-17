# Homebrew formula for roz. This repo doubles as its own tap:
#
#   brew tap vincenzorm117/roz https://github.com/vincenzorm117/roz
#   brew install roz
#
# It installs the prebuilt binary from a GitHub release. The release job in
# .github/workflows/build.yml rewrites the URLs and checksums below
# on every release tag, so don't edit them by hand.
#
# `brew install --HEAD roz` builds the latest main from source with Cargo instead.
class Roz < Formula
  desc "Work with Finder tags from the terminal"
  homepage "https://github.com/vincenzorm117/roz"

  if Hardware::CPU.arm?
    url "https://github.com/vincenzorm117/roz/releases/download/v1.2.1/roz-1.2.1-macos-arm64.tar.gz"
    sha256 "3384658f61d8227c6da3980b0e922354514d58cb199fa81b3c6c4274db110615"
  else
    url "https://github.com/vincenzorm117/roz/releases/download/v1.2.1/roz-1.2.1-macos-x86_64.tar.gz"
    sha256 "69136926cf36319b17b14dde6f4e1a88b594069f6cff6f577388fb9506db0b79"
  end

  head do
    url "https://github.com/vincenzorm117/roz.git", branch: "main"
    depends_on "rust" => :build
  end

  depends_on macos: :ventura

  def install
    # A HEAD install builds from source; a release installs the prebuilt binary
    if build.head?
      system "cargo", "install", *std_cargo_args
      zsh_completion.install "completions/_roz"
    else
      bin.install "roz"
      # Archives from v1.0.0 and earlier don't include the zsh completion
      zsh_completion.install "_roz" if File.exist?("_roz")
    end
  end

  test do
    assert_equal version.to_s, shell_output("#{bin}/roz version").strip
  end
end
