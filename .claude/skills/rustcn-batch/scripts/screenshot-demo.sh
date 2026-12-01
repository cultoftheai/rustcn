#!/usr/bin/env bash
# Screenshots one page of the demo app (examples/demo) in the light or dark theme.
# Usage: screenshot-demo.sh <page> <light|dark> <out.png> [section]
#   page:    the file name of the page in examples/demo/docs, without .md (`alert-dialog`)
#   section: a "## " heading of the page to scroll to before the screenshot
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

page="${1:?usage: screenshot-demo.sh <page> <light|dark> <out.png> [section]}"
mode="${2:?light or dark}"
out="${3:?output png}"
section="${4:-}"
here="$(cd "$(dirname "$0")" && pwd)"

cargo build -q -p rsmarkup_demo
target_dir="$(cargo metadata --format-version 1 --no-deps | sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')"
"$target_dir/debug/rsmarkup_demo" "$page" "$mode" ${section:+"$section"} &
app=$!
trap 'kill $app 2>/dev/null || true' EXIT

for _ in $(seq 1 60); do
  kill -0 "$app" 2>/dev/null || { echo "error: the demo exited before it opened its window" >&2; exit 1; }
  if id="$(swift "$here/window-id.swift" "$app" 2>/dev/null)"; then break; fi
  sleep 0.5
done
[ -n "${id:-}" ] || { echo "error: the demo window did not open" >&2; exit 1; }
sleep 2
mkdir -p "$(dirname "$out")"
screencapture -x -o -l "$id" "$out"
echo "$out"
