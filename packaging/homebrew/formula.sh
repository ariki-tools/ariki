#!/bin/sh
# Print the Homebrew formula for a release: formula.sh <tag> <checksums file>.
set -eu
tag="$1"
sums="$2"
version="${tag#v}"
base="https://github.com/ariki-tools/ariki/releases/download/$tag"
sha() { grep " ariki-$1.tar.gz\$" "$sums" | cut -d' ' -f1; }

cat <<RUBY
class Ariki < Formula
  desc "Quality gates, guardrails and observability for coding agents"
  homepage "https://ariki.tools"
  version "$version"
  license "MIT"

  on_macos do
    on_arm do
      url "$base/ariki-aarch64-apple-darwin.tar.gz"
      sha256 "$(sha aarch64-apple-darwin)"
    end
    on_intel do
      url "$base/ariki-x86_64-apple-darwin.tar.gz"
      sha256 "$(sha x86_64-apple-darwin)"
    end
  end

  on_linux do
    on_arm do
      url "$base/ariki-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "$(sha aarch64-unknown-linux-gnu)"
    end
    on_intel do
      url "$base/ariki-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "$(sha x86_64-unknown-linux-gnu)"
    end
  end

  depends_on "git"
  depends_on "lnds/kimun/kimun"

  def install
    bin.install "ariki"
  end

  def caveats
    <<~EOS
      In each repository: ariki init
      Optional linters for your languages: ariki setup --yes
    EOS
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/ariki --version")
    assert_match "deny", shell_output("#{bin}/ariki guard 'git commit --no-verify -m x'", 1)
  end
end
RUBY
