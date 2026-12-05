#!/usr/bin/env bash
# Screenshots one block of the blocks app (examples/blocks) in the light or dark theme. The PNG
# shows the window content without its title bar, at the scale of the display (2x on Retina).
# The window must fit on the screen.
# Usage: screenshot-block.sh <block> <light|dark> <out.png> [width height]
#   width, height: the logical size of the window content, 1440×900 by default
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

block="${1:?usage: screenshot-block.sh <block> <light|dark> <out.png> [width height]}"
mode="${2:?light or dark}"
out="${3:?output png}"
width="${4:-1440}"
height="${5:-900}"
here="$(cd "$(dirname "$0")" && pwd)"

cargo build -q -p rustcn_blocks
target_dir="$(cargo metadata --format-version 1 --no-deps | sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')"
"$target_dir/debug/rustcn_blocks" "$block" "$mode" "$width" "$height" &
app=$!
trap 'kill $app 2>/dev/null || true' EXIT
caffeinate -u -w "$app" &

for _ in $(seq 1 60); do
  kill -0 "$app" 2>/dev/null || { echo "error: the app exited before it opened its window" >&2; exit 1; }
  if swift "$here/window-bounds.swift" "$app" >/dev/null 2>&1; then break; fi
  sleep 0.5
done
sleep 2
bounds="$(swift "$here/window-bounds.swift" "$app" 2>/dev/null)" || { echo "error: the block window did not open" >&2; exit 1; }
read -r x y window_width window_height <<<"$bounds"
[ "$window_width" -eq "$width" ] || { echo "error: the window is ${window_width}pt wide, not ${width}pt; does it fit on the screen?" >&2; exit 1; }
mkdir -p "$(dirname "$out")"
screencapture -x -R "$x,$((y + window_height - height)),$width,$height" "$out"
echo "$out"
