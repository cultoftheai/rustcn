Port `Alert` from shadcn/ui (Base UI, nova style) to `crates/rustcn` and document it in the demo.

## Source

- Docs: https://ui.shadcn.com/docs/components/base/alert
- Downloaded with `.claude/skills/rustcn-spec/scripts/fetch-shadcn.sh https://ui.shadcn.com/docs/components/base/alert` into `target/rustcn-spec/alert/`
- Parts: `Alert`, `AlertTitle`, `AlertDescription`, `AlertAction`
- Dependencies: `Button` (in the action example only)

## Current state

`crates/rustcn/src/components/alert.rs` has `variant`, `title` and `description`. It uses the old style:
`p_4`, `gap_1`, background `theme.background`, a destructive border, and a description in
the foreground color. It has no action.

## API

```rust
pub enum AlertVariant { Default, Destructive }

impl Alert {
    pub fn new() -> Self;
    pub fn variant(self, variant: AlertVariant) -> Self;
    pub fn title(self, title: impl IntoElement) -> Self;
    pub fn description(self, description: impl IntoElement) -> Self;
    pub fn action(self, action: impl IntoElement) -> Self;
}
```

`Styled`: yes. `ParentElement`: yes. `AlertTitle`, `AlertDescription` and `AlertAction` only
hold content at a fixed place, so they are slots. No breaking changes.

## Styles

| Part / state | nova classes | GPUI |
|---|---|---|
| Root | `relative w-full grid gap-0.5 rounded-lg border px-2.5 py-2 text-left text-sm` | `.relative().w_full().flex().flex_col().gap_0p5().rounded(theme.radius_lg).border_1().border_color(theme.border).px_2p5().py_2().text_size(theme.text_sm)` |
| Root, only when an action is set | `has-data-[slot=alert-action]:pr-18` | `.when(has_action, \|root\| root.pr(px(72.)))` |
| Default | `bg-card text-card-foreground` | `.bg(theme.card).text_color(theme.card_foreground)` |
| Destructive | `text-destructive bg-card` | `.bg(theme.card).text_color(theme.destructive)` |
| Title | `font-medium` | `.font_weight(FontWeight::MEDIUM)` |
| Description, default | `text-muted-foreground text-sm` | `.text_color(theme.muted_foreground).text_size(theme.text_sm)` |
| Description, destructive | `*:data-[slot=alert-description]:text-destructive/90` | `.text_color(theme.destructive.opacity(0.9))` |
| Action | `absolute top-2 right-2` | `.absolute().top_2().right_2()` |

## Cases

- [ ] **C1. Default variant.** A card-colored callout with a muted description.
  - shadcn: `.cn-alert-variant-default`, `.cn-alert-description`
  - rustcn: `Alert::new()`
  - Example: `alert_basic`
  - Test: unit `variant_colors_use_theme_tokens` (a `fn colors(variant, theme) -> AlertColors` with background, foreground and description)
- [ ] **C2. Destructive variant.** Red title text and a red description at 90% opacity.
  - shadcn: `variant="destructive"`, `.cn-alert-variant-destructive`
  - rustcn: `.variant(AlertVariant::Destructive)`
  - Example: `alert_destructive`
  - Test: unit `variant_colors_use_theme_tokens`
- [ ] **C3. Title.** Medium weight text on the first line.
  - shadcn: `AlertTitle`, `.cn-alert-title`
  - rustcn: `.title("Payment failed")`
  - Example: `alert_basic`
  - Test: visual
- [ ] **C4. Description.** Small text below the title.
  - shadcn: `AlertDescription`, `.cn-alert-description`
  - rustcn: `.description("Your payment could not be processed.")`
  - Example: `alert_basic`
  - Test: unit `setters_store_values`
- [ ] **C5. Action.** An element pinned to the top right corner. The text keeps 72px free on the right.
  - shadcn: `AlertAction`, `.cn-alert-action`, `has-data-[slot=alert-action]:pr-18`
  - rustcn: `<Alert action=<Button size={ButtonSize::Small}>"Enable"</Button> />`
  - Example: `alert_action` (`variant="default"` is `ButtonVariant::Primary`, the default; `ButtonSize::Small` because rustcn has no `xs` button size)
  - Test: interaction `alert_action_button_receives_clicks`
- [ ] **C6. Custom colors.** `bg`, `border_color` and `text_color` override the variant colors.
  - shadcn: `className="border-amber-200 bg-amber-50 text-amber-900 dark:..."`
  - rustcn: light: `bg={rgb(0xfffbeb)} border_color={rgb(0xfde68a)} text_color={rgb(0x78350f)}` (amber 50, 200, 900). Dark, when `cx.theme().mode()` is `ThemeMode::Dark`: `bg={rgb(0x451a03)} border_color={rgb(0x78350f)} text_color={rgb(0xfffbeb)}` (amber 950, 900, 50).
  - Example: `alert_colors` (takes `cx: &App`)
  - Test: visual
- [ ] **C7. Nova layout.** Rounded border, `px_2p5`, `py_2`, `gap_0p5`, full width.
  - shadcn: `.cn-alert`
  - rustcn: `Alert::new()`
  - Example: `alert_demo`
  - Test: visual

## Demo page

`examples/demo/docs/alert.md`, in this order:

| Section | Text | Example | Kind |
|---|---|---|---|
| (preview) | - | `alert_demo` | element |
| Usage | - | - | - |
| Composition | Use the `title`, `description` and `action` attributes to build an `Alert`. | - | - |
| Basic | A basic alert with a title and description. | `alert_basic` | element |
| Destructive | Use `variant={AlertVariant::Destructive}` to create a destructive alert. | `alert_destructive` | element |
| Action | Use `action` to add a button or other action element to the alert. | `alert_action` | element |
| Custom Colors | You can customize the alert colors with the `bg`, `border_color` and `text_color` attributes. | `alert_colors` | element |
| API Reference | Rows: `variant`, `title`, `description`, `action` | - | - |

## Out of scope

| Item | Reason |
|---|---|
| Icon (`<CheckCircle2Icon />`, `has-[>svg]:grid-cols-[auto_1fr]`, `*:[svg]`) | rustcn has no icons |
| `alert-rtl` example | RTL is not ported |
| Underlined links in the title and description (`[&_a]:underline`) | Web only |
| `role="alert"`, `data-slot`, `text-balance`, `text-pretty` | Web only |

## Done when

- [ ] Every case above is checked.
- [ ] `cargo fmt`, `cargo clippy -p rustcn -p rsmarkup_demo --all-targets` and `cargo test -p rustcn -p rsmarkup_demo` pass without warnings.
- [ ] The demo page matches the shadcn page side by side, in light and dark mode.
