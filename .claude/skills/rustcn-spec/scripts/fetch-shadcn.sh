#!/usr/bin/env bash
# Downloads the Base UI sources of one shadcn/ui component or AI element and prints an inventory.
# Usage: fetch-shadcn.sh <https://ui.shadcn.com/docs/components/base/<component> | component>
#        fetch-shadcn.sh <https://ui.shadcn.com/docs/ai-elements/base/<element> | ai-<element>>
# Output: target/rustcn-spec/<component>/{page.mdx,component.tsx,styles.css,examples/*.tsx}
#         target/rustcn-spec/ai-<element>/{page.mdx,examples/*.tsx} for an AI element
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

input="${1:?usage: fetch-shadcn.sh <shadcn-url | component | ai-<element>>}"
case "$input" in
  http*://ui.shadcn.com/docs/components/*) kind=component ;;
  http*://ui.shadcn.com/docs/ai-elements/*) kind=ai ;;
  http*) echo "error: not a shadcn component or AI element page: $input" >&2; exit 1 ;;
  ai-*) kind=ai ;;
  *) kind=component ;;
esac
slug="${input%%[?#]*}"
slug="${slug%/}"
slug="${slug##*/}"
if [ "$kind" = ai ]; then
  slug="${slug#ai-}"
  page="ai-$slug"
  docs="ai-elements"
else
  page="$slug"
  docs="components"
fi

repo="shadcn-ui/ui"
out="target/rustcn-spec/$page"
rm -rf "$out/examples"
mkdir -p "$out/examples"

fetch() {
  if ! gh api "repos/$repo/contents/$1" -H "Accept: application/vnd.github.raw" > "$2" 2>/dev/null; then
    rm -f "$2"
    return 1
  fi
}

rm -f "$out/component.tsx" "$out/styles.css"
fetch "apps/v4/content/docs/$docs/base/$slug.mdx" "$out/page.mdx" \
  || { echo "error: no Base UI docs page for '$slug' in $docs" >&2; exit 1; }
if [ "$kind" = component ]; then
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
fi

previews=$(awk '/<ComponentPreview/ { p = 1 } p && match($0, /name="[^"]*"/) { print substr($0, RSTART + 6, RLENGTH - 7) } p && /\/>/ { p = 0 }' "$out/page.mdx" | grep -v -e '-rtl$' -e "^$slug$" | awk '!seen[$0]++')
for name in $previews; do
  fetch "apps/v4/examples/base/$name.tsx" "$out/examples/$name.tsx" \
    || echo "warning: no example apps/v4/examples/base/$name.tsx" >&2
done

rust_file="crates/rustcn/src/components/${slug//-/_}.rs"
echo "== $page: files in $out"
(cd "$out" && wc -l page.mdx component.tsx styles.css examples/*.tsx 2>/dev/null) || true
echo
echo "== page sections (page.mdx)"
grep -nE '^#{2,3} |name="' "$out/page.mdx" || true
if [ -f "$out/component.tsx" ]; then
  echo
  echo "== parts, variants and dependencies (component.tsx)"
  grep -nE '^function |^export |cva\(|variants: \{|defaultVariants|^ {6}[a-z-]+: |^ {6}"[a-z-]+": |from "@/registry' "$out/component.tsx" || true
fi
if [ "$kind" = ai ]; then
  echo
  echo "== built with (an AI element has no component.tsx or styles.css)"
  grep -niE 'built with|ComponentSource|shadcn@latest add' "$out/page.mdx" || true
  exit 0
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
