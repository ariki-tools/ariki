# ariki for homebrew-core

`ariki.rb` here is the formula to submit to `Homebrew/homebrew-core`, so that
`brew install ariki` works without the tap. It differs from the tap's formula
(`packaging/homebrew/formula.sh`): it builds from source with Rust, as homebrew-core requires,
and it does not depend on kimün, which is not in homebrew-core; a caveat points to it instead.

## When

homebrew-core accepts a new formula when the repository is at least 30 days old and shows
interest beyond its author: 75 stars, 30 forks or 30 watchers, or 225 / 90 / 90 when the author
submits it ([policy](https://docs.brew.sh/Acceptable-Formulae)).

## Test it locally

```bash
brew tap-new --no-git ariki-local/coretest
cp packaging/homebrew/core/ariki.rb "$(brew --repository ariki-local/coretest)/Formula/"
brew trust --formula ariki-local/coretest/ariki
brew style ariki-local/coretest/ariki
brew audit --new --strict --online --formula ariki-local/coretest/ariki
brew install --build-from-source ariki-local/coretest/ariki
brew test ariki-local/coretest/ariki
brew uninstall ariki && brew untap ariki-local/coretest
```

Last run (0.3.0, macOS arm64, Homebrew 7.0): style and audit clean, livecheck finds 0.3.0, built
from source in 39 s, `brew test` passes, linked only to system libraries. The popularity check
only runs inside homebrew-core.

## Submit

Update `url` and `sha256` to the latest release, then from a fork of homebrew-core add
`Formula/a/ariki.rb` and open the pull request; `brew bump-formula-pr` keeps it current after.
