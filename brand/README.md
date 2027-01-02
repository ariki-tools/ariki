# Ariki brand kit

The mark is a moai with its red *pukao*. Read [the story of the name](https://ariki.tools/name/).
Run `just brand` to rebuild the assets in `site/public/` after changing
`logo.svg`, `avatar.svg` or `social-preview.html`.

## What the home page promises

**Build software you can trust, with or without AI.**

Show what that means for someone making a change. A first-time contributor
can see where a function got harder to follow. A team maintaining an older
project can compare new duplication with what it inherited. A reviewer can
ask which revision the checks covered. Use a concrete example before listing
tools. Put setup steps in the walkthrough.

Keep the history example in both [English](../site/public/llms.txt) and
[Spanish](../site/public/es/llms.txt) assistant guides grounded in one task.
`ariki guide --task history --json` recommends how to inspect this checkout.
Only the subsequent stats command reports activity.

When showing [activity across checkouts](../site/src/content/docs/docs/reference/data-and-privacy.md#compare-checkouts),
use public aliases in `ariki stats --checkout LABEL=PATH` and synthetic paths
in examples. Label `--git-phases` results as recorded checks. A successful
pre-push check cannot tell you whether the remote accepted the push.
Include the time window and the number of valid samples beside
each latency percentile. A higher event count can reflect retries. It cannot
establish adoption, time saved or defects prevented.

When illustrating the [caller search](../site/src/content/docs/docs/reference/commands.md#check-a-caller-search),
label matches as candidates and show the search status. A complete scan
with zero matches cannot establish that a function is safe to remove.

### Why this message

- [The first growth-focused home page](https://github.com/ariki-tools/ariki/pull/33)
  followed a project from its first release to an imagined 500th commit.
  The point is being able to understand and change the code as it grows.
- [The AI-DLC comparison](../docs/AI_DLC_RESEARCH.md) asks how to tell
  whether a check ran and which code it covered. Make trust concrete by
  showing the evidence and its limits. A passing check cannot prove that
  software is safe or that it solves the right problem.
- [Who Ariki serves](../docs/architecture/vision.md) and [why feedback
  timing matters](../docs/WHY.md) explain why the terminal works on its
  own and why a connected agent should hear about problems while editing.
- [Release growth](../site/public/assets/releases.csv) compares 30 releases from
  v0.5.0 to v0.24.1 using Kimün 0.55.0 and the same configuration. Keep
  the [home page chart](../site/src/components/ReleaseGrowth.astro) and CSV
  at `#dogfood`. Link to the [English](https://ariki.tools/releases/) or
  [Spanish](https://ariki.tools/es/releases/) table for the commits, download
  and method. [Reproduce the series](../site/tools/releases.py) in a full clone
  with tags. Keep the version range explicit when the product advances.
- [The earlier archive](../site/public/assets/history.csv) includes one
  Python baseline and 48 Rust commits measured with Kimün 0.53.0. Link
  each table to its interactive archive at `/history/` or `/es/history/`.
  Keep the rewrite separate from the release trend. The
  measurements describe this project and cannot establish that Ariki caused
  the improvement or that people found the code easier to maintain.

### Review a change to the message

Check the headline, preview and example in both languages. Ask a new
reader what Ariki helps them do, whether they need an AI account and how
they could verify a claim. A build can check matching titles and links.
It cannot answer those questions for the reader.

## Files

| File | Size | Use |
|---|---|---|
| `logo.svg` | vector, transparent | the mark itself: website, README, documents |
| `avatar.svg`, `avatar-1024.png`, `avatar-512.png` | square, sea blue | profile pictures; the mark has room for a circular crop |
| `social-preview.png` | 1280 × 640 | link previews (GitHub, Slack, X, LinkedIn, WhatsApp) |
| `favicon.ico` | 16, 32, 48 | browser tab |
| `apple-touch-icon.png` | 180 × 180 | iOS home screen |
| `icon-192.png`, `icon-512.png` | square | web app manifest, Android |

## Where each one goes

| Platform | What | How |
|---|---|---|
| GitHub organization `ariki-tools` | `avatar-1024.png` | Organization → Settings → Profile → Profile picture (no API) |
| GitHub repository `ariki` | `social-preview.png` | Repository → Settings → General → Social preview (no API) |
| GitHub repository `homebrew-tap` | `social-preview.png` | same, on that repository |
| crates.io, GitHub README | `logo.svg` | already at the top of README.md, from ariki.tools |
| ariki.tools | favicons, manifest, Open Graph image | already wired in `site/` |
| Email (`andres@`, `hola@ariki.tools`) | `avatar-1024.png` | gravatar.com, one per address: mail clients that read Gravatar show it |
| A new account anywhere (X, Bluesky, Mastodon, LinkedIn, Discord…) | `avatar-1024.png` as picture, `social-preview.png` as banner where it fits | add a row here when you open it |

## Colors and type

| Name | Hex | Where |
|---|---|---|
| Sea | `#0b3a5b` | backgrounds, avatar |
| Pukao | `#c8452c` | the accent: buttons, highlights |
| Stone | `#8a7867`, `#76655a` | the mark |
| Sand | `#f3ead8` | text on sea |

Headings in **Archivo** 800, text in **Inter**, code in **JetBrains Mono** (all SIL Open Font
License).

## Respect

The moai is the heritage of the Rapa Nui people. Use the mark as it is: no jokes, no
distortions, no merchandise without thinking about who it belongs to.
