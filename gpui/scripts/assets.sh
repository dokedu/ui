#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
python3 -I scripts/gen_palette.py ../vue/assets/css/radix-colors.css > "$tmp/palette.rs"
python3 -I scripts/gen_icons.py > "$tmp/icons.json"
node scripts/gen_gallery.mjs > "$tmp/gallery.json"
for file in crates/kit/src/palette.rs crates/kit/assets/icons.json crates/kit/assets/gallery.json; do
  if [[ ${1:-} == --check ]]; then
    cmp -s "$tmp/${file##*/}" "$file" || { echo "$file is stale. Run mise run gpui:assets." >&2; exit 1; }
  else
    cp "$tmp/${file##*/}" "$file"
  fi
done