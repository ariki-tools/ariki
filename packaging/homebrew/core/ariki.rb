class Ariki < Formula
  desc "Quality gates, guardrails and observability for AI coding agents"
  homepage "https://ariki.tools"
  url "https://github.com/ariki-tools/ariki/archive/refs/tags/v0.3.0.tar.gz"
  sha256 "16dd9d224a6529f1486497940b06e5fba7647018327a4b3bb49b0547f82eabff"
  license "MIT"
  head "https://github.com/ariki-tools/ariki.git", branch: "main"

  depends_on "rust" => :build

  def install
    system "cargo", "install", *std_cargo_args
  end

  def caveats
    <<~EOS
      ariki's code-health gates use kimün (km); without it they are skipped.
        brew install lnds/kimun/kimun
      Or let ariki install what a repository needs:
        cd your-repo && ariki setup --yes
    EOS
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/ariki --version")
    assert_match "guard.no-verify", shell_output("#{bin}/ariki guard 'git commit --no-verify -m x'", 1)

    system "git", "init", "--initial-branch=main"
    system bin/"ariki", "init", "--agents", "claude"
    assert_path_exists testpath/".ariki.toml"
    assert_match "ariki hook claude", (testpath/".claude/settings.json").read
  end
end
