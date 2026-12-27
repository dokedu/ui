#!/usr/bin/env bash
# Median frame time of a kitchen page, redrawing continuously off-screen: scripts/fps.sh <slug> [debug|release]
# The kitchen lifts GPUI's 30fps cap for inactive windows in this mode; the display's refresh rate is the floor.
set -euo pipefail
cd "$(dirname "$0")/.."
slug=$1; profile=${2:-debug}
flag=""; [[ $profile == release ]] && flag="--release"
cargo build -q $flag -p kitchen
log=$(mktemp)
KITCHEN_FPS=1 KITCHEN_SCREENSHOT=1 KITCHEN_PAGE="$slug" "./target/$profile/kitchen" 2>"$log" &
pid=$!
sleep 8
kill $pid 2>/dev/null || true
wait $pid 2>/dev/null || true
grep '^frame' "$log" | tail -n +20 | awk '{gsub("ms","",$2); print $2}' | sort -n | awk '{a[NR]=$1} END {if (NR) printf "%s %s: median frame %.1fms over %d frames\n", "'"$slug"'", "'"$profile"'", a[int((NR+1)/2)], NR; else print "no frames"}'
rm -f "$log"
