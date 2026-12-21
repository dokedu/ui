#!/usr/bin/env bash
# Side-by-side parity captures: Dokedu's kitchen page (left) and Strata's (right), full length.
#   scripts/parity/compare.sh <light|dark> <slug>...
# Writes target/parity/<slug>-<scheme>-<run>-<n>.png (split into parts about 2400px tall) and prints the paths.
# <run> is a timestamp: every run gets new file names, because image viewers (and agent tools) may cache by
# path and show a stale capture.
# Needs the Dokedu kitchen at DOKEDU_URL (default http://localhost:3000). Neither capture touches the
# user's browser or screen: Dokedu renders in a private headless Chrome, Strata in an off-screen window.
set -euo pipefail
cd "$(dirname "$0")/../.."
scheme=$1; shift
node=${NODE:-node}
mkdir -p target/parity/dokedu target/parity/strata
"$node" scripts/parity/dokedu.mjs target/parity/dokedu "$scheme" "$@" >/dev/null
for slug in "$@"; do
  # Same article width as Dokedu's capture (2x pixels)
  width=$(( $(sips -g pixelWidth "target/parity/dokedu/$slug-$scheme.png" | awk '/pixelWidth/ {print $2}') / 2 ))
  # Tall enough for the whole page (Dokedu's length plus headroom), at least 6000px
  height=$(( $(sips -g pixelHeight "target/parity/dokedu/$slug-$scheme.png" | awk '/pixelHeight/ {print $2}') / 2 + 400 ))
  (( height < 6000 )) && height=6000
  out="target/parity/strata/$slug-$scheme.png"
  # A screenshot holds at most 16384px (8192pt at 2x); longer pages are captured in two parts and stacked
  part=8000
  if (( height > part + 100 )); then
    ./scripts/screenshot.sh "$slug" "$scheme" "$out.top.png" KITCHEN_ARTICLE=1 KITCHEN_WIDTH="$width" \
      KITCHEN_HEIGHT=$(( part + 100 )) >/dev/null
    ./scripts/screenshot.sh "$slug" "$scheme" "$out.bottom.png" KITCHEN_ARTICLE=1 KITCHEN_WIDTH="$width" \
      KITCHEN_HEIGHT=$(( height - part + 50 )) KITCHEN_OFFSET=$(( part - 50 )) >/dev/null
    swift scripts/parity/compose.swift --stack "$out" "$out.top.png" "$out.bottom.png" $(( part * 2 )) 100
    rm -f "$out.top.png" "$out.bottom.png"
  else
    ./scripts/screenshot.sh "$slug" "$scheme" "$out" KITCHEN_ARTICLE=1 KITCHEN_WIDTH="$width" \
      KITCHEN_HEIGHT="$height" >/dev/null
  fi
  run=$(date +%H%M%S)
  swift scripts/parity/compose.swift "target/parity/$slug-$scheme-$run.png" \
    "target/parity/dokedu/$slug-$scheme.png" "target/parity/strata/$slug-$scheme.png" 2400
done
