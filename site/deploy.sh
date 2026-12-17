#!/bin/sh
# Build and publish ariki.tools to Cloudflare Pages: Astro + Starlight site plus /install.sh.
# Needs Python 3.9+, bun, wrangler logged in (bunx wrangler login) and a Pages project named "ariki".
set -eu
case "${1:-}" in
  --check|"") ;;
  *) echo "Usage: sh site/deploy.sh [--check]" >&2; exit 2 ;;
esac
python3 -c 'import sys; sys.exit(sys.version_info < (3, 9))' || {
  echo "Ariki website tests require Python 3.9+ on PATH as python3." >&2
  exit 1
}
here=$(cd "$(dirname "$0")" && pwd)
out="$here/dist"
bun install --cwd "$here" --frozen-lockfile --silent
node "$here/../tests/svg-selector.mjs"
bun run --cwd "$here" build
cp "$here/../install.sh" "$out/install.sh"
python3 "$here/../tests/site.py" "$out"
[ "${1:-}" != "--check" ] || exit 0
bunx wrangler pages deploy "$out" --project-name ariki --branch main
