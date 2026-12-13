# ariki brand kit

The mark is a moai with its red *pukao*: *ariki* is Rapa Nui for chief (the full story is in the
README, [The name](../README.md#the-name), and on [ariki.tools](https://ariki.tools/#name)). Use the files here, so
every place ariki appears looks the same. Rebuild them all with `just brand` after changing
`logo.svg`, `avatar.svg` or `social-preview.html`.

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
