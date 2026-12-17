#!/bin/sh
# Publish ariki.tools to Cloudflare Pages: the static site plus the installer at /install.sh.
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
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
cp "$here"/index.html "$here"/_headers "$here"/favicon.ico "$here"/apple-touch-icon.png \
  "$here"/404.html "$here"/robots.txt "$here"/sitemap.xml "$here"/llms.txt \
  "$here"/site.webmanifest "$out"/
mkdir -p "$out/name" "$out/es/name" "$out/assets" "$out/docs" "$out/es/docs"
cp "$here"/assets/*.svg "$here"/assets/*.png "$here"/assets/history.csv "$here"/assets/history.js "$here"/assets/history-data.js "$here"/assets/site.js "$here"/assets/style.css "$out/assets/"
cp "$here/name/index.html" "$out/name/"
cp "$here/es/name/index.html" "$out/es/name/"
cp "$here/docs/index.html" "$out/docs/"
cp "$here/es/index.html" "$here/es/llms.txt" "$out/es/"
cp "$here/es/docs/index.html" "$out/es/docs/"
cp "$here/../install.sh" "$out/install.sh"
python3 "$here/../tests/site.py" "$out"
[ "${1:-}" != "--check" ] || exit 0
bunx wrangler pages deploy "$out" --project-name ariki --branch main
