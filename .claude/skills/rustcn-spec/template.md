Port `<Component>` from shadcn/ui (Base UI, nova style) to `crates/rustcn` and document it in the demo.

## Source

- Docs: https://ui.shadcn.com/docs/components/base/<component>
- Downloaded with `.claude/skills/rustcn-spec/scripts/fetch-shadcn.sh https://ui.shadcn.com/docs/components/base/<component>` into `target/rustcn-spec/<component>/`
- Parts: `<Component>`, `<ComponentPart>`, ...
- Dependencies: <ported components it uses, or "none">

## Current state

<"`crates/rustcn/src/components/<component>.rs` does not exist." or what the file supports today and what differs from the nova style.>

## API

```rust
pub enum <Component>Variant { Default, ... }

impl <Component> {
    pub fn new() -> Self;
    pub fn variant(self, variant: <Component>Variant) -> Self;
    ...
}
```

<Traits: `Styled` yes/no, `ParentElement` yes/no. Breaking changes, or "No breaking changes.">

## Styles

| Part / state | nova classes | GPUI |
|---|---|---|
| Root | `...` | `...` |

## Cases

- [ ] **C1. <name>.** <one sentence: what the user sees or does>
  - shadcn: <class rule, prop or example>
  - rustcn: <API call>
  - Example: `<example_name>`
  - Test: <unit, layout, interaction or visual> `<test_name>`

## Demo page

`examples/demo/docs/<component>.md`, in this order:

| Section | Text | Example | Kind |
|---|---|---|---|
| (preview) | - | `<component>_demo` | element |
| Usage | - | - | - |
| ... | <the shadcn text, adapted to rustcn> | `...` | element or view |
| API Reference | - | - | - |

## Out of scope

| Item | Reason |
|---|---|
| RTL example | RTL is not ported |

## Done when

- [ ] Every case above is checked.
- [ ] `cargo fmt`, `cargo clippy -p rustcn -p rsmarkup_demo --all-targets` and `cargo test -p rustcn -p rsmarkup_demo` pass without warnings.
- [ ] The demo page matches the shadcn page side by side, in light and dark mode.
