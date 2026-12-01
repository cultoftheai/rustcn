#!/usr/bin/env bash
# Downloads the Base UI sources of one shadcn/ui component and prints an inventory.
# Usage: fetch-shadcn.sh <https://ui.shadcn.com/docs/components/base/<component> | component>
# Output: target/rustcn-spec/<component>/{page.mdx,component.tsx,styles.css,examples/*.tsx}
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

input="${1:?usage: fetch-shadcn.sh <shadcn-url | component>}"
case "$input" in
  http*://ui.shadcn.com/docs/components/*) ;;
  http*) echo "error: not a shadcn component page: $input" >&2; exit 1 ;;
esac
slug="${input%%[?#]*}"
slug="${slug%/}"
slug="${slug##*/}"

repo="shadcn-ui/ui"
out="target/rustcn-spec/$slug"
rm -rf "$out/examples"
mkdir -p "$out/examples"

fetch() {
  if ! gh api "repos/$repo/contents/$1" -H "Accept: application/vnd.github.raw" > "$2" 2>/dev/null; then
    rm -f "$2"
    return 1
  fi
}

fetch "apps/v4/content/docs/components/base/$slug.mdx" "$out/page.mdx" \
  || { echo "error: no Base UI docs page for '$slug'" >&2; exit 1; }
fetch "apps/v4/registry/bases/base/ui/$slug.tsx" "$out/component.tsx" \
  || echo "warning: no registry component apps/v4/registry/bases/base/ui/$slug.tsx" >&2

title=$(sed -n 's/^title: *//p' "$out/page.mdx" | head -1)
fetch "apps/v4/registry/styles/style-nova.css" "$out/style-nova.css" \
  || { echo "error: could not download apps/v4/registry/styles/style-nova.css" >&2; exit 1; }
awk -v mark="/* MARK: $title */" '
  index($0, "/* MARK:") { inside = (index($0, mark) > 0) }
  inside { print }
' "$out/style-nova.css" > "$out/styles.css"
rm "$out/style-nova.css"
[ -s "$out/styles.css" ] || echo "warning: no '/* MARK: $title */' section in style-nova.css; search it for .cn-$slug" >&2

previews=$(grep -o 'name="[^"]*"' "$out/page.mdx" | sed 's/name="\(.*\)"/\1/' | grep -v -e '-rtl$' -e "^$slug$" | awk '!seen[$0]++')
for name in $previews; do
  fetch "apps/v4/examples/base/$name.tsx" "$out/examples/$name.tsx" \
    || echo "warning: no example apps/v4/examples/base/$name.tsx" >&2
done

rust_file="crates/rustcn/src/components/${slug//-/_}.rs"
echo "== $slug: files in $out"
(cd "$out" && wc -l page.mdx component.tsx styles.css examples/*.tsx 2>/dev/null)
echo
echo "== page sections (page.mdx)"
grep -nE '^#{2,3} |name="' "$out/page.mdx" || true
if [ -f "$out/component.tsx" ]; then
  echo
  echo "== parts, variants and dependencies (component.tsx)"
  grep -nE '^function |^export |cva\(|variants: \{|defaultVariants|^ {6}[a-z-]+: |^ {6}"[a-z-]+": |from "@/registry' "$out/component.tsx" || true
fi
echo
echo "== style rules (styles.css)"
grep -nE '^ *\.cn-' "$out/styles.css" || true
echo
echo "== current rustcn implementation"
if [ -f "$rust_file" ]; then
  grep -nE 'pub (fn|struct|enum) |^ {4}[A-Z][A-Za-z]*,$' "$rust_file" || true
else
  echo "none: $rust_file does not exist"
fi
