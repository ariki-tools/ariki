#!/bin/sh
# Publish ariki.tools to Cloudflare Pages: the static site plus the installer at /install.sh.
# Needs bun, wrangler logged in (bunx wrangler login) and a Pages project named "ariki".
set -eu
here=$(cd "$(dirname "$0")" && pwd)
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
cp -R "$here"/index.html "$here"/_headers "$here"/favicon.ico "$here"/apple-touch-icon.png \
  "$here"/site.webmanifest "$here"/assets "$here"/docs "$here"/es "$out"/
cp "$here/../install.sh" "$out/install.sh"
bunx wrangler pages deploy "$out" --project-name ariki --branch main
