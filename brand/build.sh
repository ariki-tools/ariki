#!/bin/sh
# Rebuild every image of the brand kit from logo.svg, avatar.svg and social-preview.html.
# Needs rsvg-convert and ImageMagick (brew install librsvg imagemagick) and Google Chrome.
set -eu
cd "$(dirname "$0")"
for size in 1024 512; do rsvg-convert -w "$size" -h "$size" avatar.svg -o "avatar-$size.png"; done
rsvg-convert -w 180 -h 180 avatar.svg -o apple-touch-icon.png
rsvg-convert -w 192 -h 192 avatar.svg -o icon-192.png
rsvg-convert -w 512 -h 512 avatar.svg -o icon-512.png
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
for size in 16 32 48; do rsvg-convert -w "$size" -h "$size" logo.svg -o "$tmp/$size.png"; done
magick "$tmp/16.png" "$tmp/32.png" "$tmp/48.png" favicon.ico
chrome="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
"$chrome" --headless=new --disable-gpu --hide-scrollbars --user-data-dir="$tmp/chrome" \
  --window-size=1280,640 --virtual-time-budget=8000 \
  --screenshot="$PWD/social-preview.png" "file://$PWD/social-preview.html" >/dev/null 2>&1
cp favicon.ico apple-touch-icon.png ../site/public/
cp icon-192.png icon-512.png social-preview.png ../site/public/assets/
cp logo.svg ../site/public/assets/logo.svg
echo "brand kit rebuilt; site copies updated"
