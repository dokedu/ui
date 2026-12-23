#!/usr/bin/env bash
# Screenshots one kitchen page: scripts/screenshot.sh <page-slug> <light|dark> <out.png> [extra env, e.g. KITCHEN_OPEN=dialog]
# Captures only the kitchen's own window (by process id), so it is safe to run while other kitchens are open.
set -euo pipefail
cd "$(dirname "$0")/.."
slug=$1; scheme=$2; out=$3; shift 3
cargo build --locked -q -p kitchen
env KITCHEN_SCREENSHOT=1 KITCHEN_PAGE="$slug" KITCHEN_SCHEME="$scheme" "$@" ./target/debug/kitchen >/dev/null 2>&1 &
pid=$!
trap 'kill $pid 2>/dev/null || true' EXIT
for _ in $(seq 1 40); do
  id=$(swift scripts/window-id.swift "$pid" 2>/dev/null || true)
  [[ -n "$id" ]] && break
  sleep 0.25
done
[[ "$id" =~ ^[0-9]+$ ]] || { echo "Kitchen window unavailable" >&2; exit 1; }
sleep 1.5
screencapture -x -o -l"$id" "$out"
echo "$out"
