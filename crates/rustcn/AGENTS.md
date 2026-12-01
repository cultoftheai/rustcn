# AGENTS.md — rustcn

How to write a component in `crates/rustcn`. Read this file before you add or change a
component. To document the component in the demo app, follow the root `AGENTS.md`.

## Rules

1. Port the shadcn **Base UI** version in the **nova** style. That is what
   `https://ui.shadcn.com/docs/components/base/<component>` shows. The
   `rustcn-spec` skill downloads its sources to `target/rustcn-spec/<component>/`.
   Always use shadcn **v4** as the reference: the files under `apps/v4/` in `shadcn-ui/ui`.
   Never take a class, a size or a color from v3 or from memory, for example the old HSL
   tokens such as `hsl(0 62.8% 30.6%)`.
2. Copy the patterns of the existing components. Do not invent a new pattern when one of
   these fits:

   | Need | Reference file |
   |---|---|
   | Variants and sizes, hover and disabled, click handler | `src/components/button.rs` |
   | Text slots (`title`, `description`) | `src/components/alert.rs` |
   | Parts that the user composes (`AccordionItem`) | `src/components/accordion.rs` |
   | Controlled value (`value` + `on_change`) | `src/components/accordion.rs` |
   | Focus, keyboard actions | `src/components/alert_dialog.rs` |
   | Overlay above the page, backdrop | `src/components/alert_dialog.rs` |
   | An icon (`<ChevronDownIcon />`) | `src/icon.rs`, see "Icons" below |

3. Never fake a feature. If a case needs something rustcn does not have (animations,
   a component that is not ported), leave it out and list it as out of scope.
4. Keep the public API of existing components. You can add methods. Rename or remove a
   method only when the spec marks it as a breaking change.
5. Implement only what the spec lists. No extra options, no speculative helpers.

## Files

- One component per file: `src/components/<component>.rs`, with `-` replaced by `_`
  (`button-group` becomes `src/components/button_group.rs`). Shared code (`theme.rs`,
  `icon.rs`, `assets.rs`, `macros.rs`) stays in `src/`.
- When the file also holds a separate mechanism (an animation, an open and close state
  machine), move it with its unit tests to a submodule `src/components/<component>/<part>.rs`,
  declared with `mod <part>;` in the component file. See `accordion/panel.rs` and
  `alert_dialog/lifecycle.rs`. Do not split a file only because it is long.
- The file starts with a module doc: `//! shadcn \`<ButtonGroup>\`.`
- In `src/components/mod.rs`, add `pub(crate) mod <component>;`. In `src/lib.rs`, add the
  `pub use` and the `prelude` entries. Keep each list alphabetical.
- Order inside the file: imports, public enums, the struct, `impl_styled!` and
  `impl_parent_element!`, `impl Component` (`new` and setters), `impl RenderOnce`,
  private helpers, `#[cfg(test)] mod tests`.

## From shadcn to a rustcn API

| shadcn | rustcn |
|---|---|
| A component `<Alert>` | `#[derive(IntoElement)] pub struct Alert` with `pub fn new() -> Self`. Derive `Default` when no field needs `#[track_caller]`. |
| `variant="destructive"` | `pub enum AlertVariant` with `#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]` and `#[default]` on the shadcn default. Setter `variant(AlertVariant)`. |
| Enum value names | PascalCase of the shadcn value: `default` → `Default`, `destructive` → `Destructive`, `sm` → `Small`, `lg` → `Large`, `xs` → `ExtraSmall`, `icon-sm` → `IconSmall`. Existing enums (`ButtonVariant::Primary`) keep their names. |
| A boolean prop `disabled` | `fn disabled(mut self, disabled: bool) -> Self` |
| A part that only holds content at a fixed place (`AlertTitle`, `AlertDescription`, `AlertAction`, `DialogFooter`) | A slot setter on the parent: `fn title(mut self, title: impl IntoElement) -> Self`, stored as `Option<AnyElement>`. |
| A part that the user arranges or repeats (`CardHeader`, `TabsTrigger`, `SelectItem`, `TableRow`) | Its own struct with `new()`, `Styled` and `ParentElement`. |
| A part that shows data of its parent (`ProgressValue` shows the value) | A setter on the parent: `show_value(bool)`. |
| A part that only builds the DOM (`ProgressTrack`, `SwitchThumb`) | No public API. The parent renders it in a private helper. |
| `className` | `impl_styled!(Component)` and a `style: StyleRefinement` field. |
| `children` | `impl_parent_element!(Component)` and a `children: Vec<AnyElement>` field. |
| `onClick` | `on_click(impl Fn(&ClickEvent, &mut Window, &mut App) + 'static)`, stored as `Option<Box<dyn Fn ...>>`. |
| `checked` + `onCheckedChange` | Controlled: `checked(bool)` + `on_change(impl Fn(bool, &mut Window, &mut App) + 'static)`. The component never stores the state; the caller's view does. |
| `value` + `onValueChange` | Controlled: `value(T)` + `on_change(impl Fn(T, &mut Window, &mut App) + 'static)`. |
| `open` + `onOpenChange` | Controlled: `open(bool)` + `on_close(impl Fn(&mut Window, &mut App) + 'static)`, like `AlertDialog`. |
| Typed text, caret, focus | An entity `<Component>State` with `EventEmitter`. |
| An element that is clicked or hovered | A field `id: ElementId` set from the call site: `#[track_caller] fn new()` with `ElementId::CodeLocation(*Location::caller())`, an `id(impl Into<ElementId>)` setter, and a `#[track_caller] impl Default`. See `button.rs`. |

## Styles

Take the classes from `styles.css` (the nova rules of the component) and from the
class strings in `component.tsx`. A `data-[slot=x]` selector styles the part `x`.

- Colors, radii and font sizes come from `cx.theme()`. Never write a color literal in a
  component. (Demo examples may, when shadcn uses a color that is not a token.)
- If a token is missing (for example `rounded-xl`), add it to `Theme` in `src/theme.rs`
  for both `light()` and `dark()`, and extend the theme tests.
- Take the value of a color token from `apps/v4/app/globals.css` (`:root` for `light()`,
  `.dark` for `dark()`). Convert the `oklch` value to `hsl`.
- Put the variant colors in a pure function, for example
  `fn colors(variant: AlertVariant, theme: &Theme) -> AlertColors` or a
  `ButtonColors::new`. Put the sizes in a function like `fn sized(button, size)`. Tests
  call these functions directly.
- Apply the user style after the base styles and before the children:
  `root.style().refine(&self.style);`
- Breakpoint prefixes `sm:` and `md:` apply: the demo window is wider than 768px.

| Tailwind | GPUI |
|---|---|
| `bg-primary`, `text-muted-foreground`, `border-input` | `.bg(theme.primary)`, `.text_color(theme.muted_foreground)`, `.border_color(theme.input)` |
| `text-destructive/90`, `hover:bg-primary/80` | `theme.destructive.opacity(0.9)`, `theme.primary.opacity(0.8)` |
| `border` | `.border_1().border_color(theme.border)` |
| `rounded-md`, `rounded-lg`, `rounded-full` | `.rounded(theme.radius_md)`, `.rounded(theme.radius_lg)`, `.rounded_full()` |
| `text-xs`, `text-sm` | `.text_size(theme.text_xs)`, `.text_size(theme.text_sm)` |
| `font-medium`, `font-semibold` | `.font_weight(FontWeight::MEDIUM)`, `.font_weight(FontWeight::SEMIBOLD)` |
| `font-mono` | `.font_family(theme.font_mono.clone())`. `font-sans` (Geist) comes from the window root, which sets `theme.font_sans`. |
| `h-9`, `size-4`, `px-2.5`, `gap-0.5` | `.h(px(36.))`, `.size(px(16.))`, `.px_2p5()`, `.gap_0p5()` (1 unit = 4px) |
| `flex`, `flex-col`, `items-center`, `justify-between` | `.flex()`, `.flex_col()`, `.items_center()`, `.justify_between()` |
| `grid` with one column | `.flex().flex_col()` |
| `absolute top-2 right-2` | `.absolute().top_2().right_2()`, and `.relative()` on the parent |
| `shadow-xs`, `shadow-sm` | `.shadow_sm()` |
| `hover:...`, `active:...` | `.hover(\|style\| style...)`, `.active(\|style\| style...)`. They need an element id: `div().id(id)`. |
| `disabled:opacity-50 disabled:pointer-events-none` | `.opacity(0.5)`, `.cursor_default()` and no event handler |
| `ring-3 ring-ring/50` | `.shadow(vec![BoxShadow { color: theme.ring.opacity(0.5), offset: point(px(0.), px(0.)), blur_radius: px(0.), spread_radius: px(3.) }])` |
| `dark:...` that is not a token | `if theme.mode() == ThemeMode::Dark` |

Out of scope unless the spec says otherwise: `focus-visible`
rings on elements that cannot take focus, `animate-*`, `transition-*` and `duration-*`,
`after:` and `before:` pseudo-elements, `role`, RTL, `text-balance` and `text-pretty`. The
`aria-*` and `data-*` attributes are web only, but the styles they turn on are states
(`aria-invalid:border-destructive` becomes an `invalid(bool)` setter).

## Icons

rustcn ships lucide icons, the icon set of shadcn/ui. `Icon::new(IconName::ChevronDown)`
renders one at 16px (`size-4`) in the text color of its parent, like lucide's
`currentColor`. Style it like any element: `.size_6()`, `.text_color(theme.muted_foreground)`.
The SVG files are in `assets/icons/` and `rustcn::Assets` serves them; the app registers it
with `Application::new().with_assets(rustcn::Assets)`.

- An icon inside a component (the accordion chevron) is an `Icon` the component renders.
- An icon the user passes (`<InfoIcon />` as a child of `<Alert>`, styled by
  `has-[>svg]:...` and `*:[svg]:...`) is a slot: `icon(impl IntoElement)`.
- To add an icon, copy `<name>.svg` unchanged from
  `https://unpkg.com/lucide-static@latest/icons/` to `assets/icons/` and add
  `PascalName => "<name>"` to the `icons!` list in `src/icon.rs`, in alphabetical order. Use
  the lucide file name, not the lucide-react alias: `CheckCircle2Icon` is `circle-check`,
  `AlertCircleIcon` is `circle-alert`, `AlertTriangleIcon` is `triangle-alert`.

## Clean code

- No comments inside function bodies. Put a `///` doc comment on every public item and on a
  private helper when its name is not enough.
- `render` reads as a list of named steps. Move each step into a helper with a clear name
  (`base`, `sized`, `interactive` in `button.rs`). One level of abstraction per function.
- Keep functions short. If a function does two things, split it.
- No `unwrap` or `expect` outside tests. No `#[allow(...)]`: fix the clippy warning.
- Match the style of the neighbouring code. Run `cargo fmt`.

## GPUI pitfalls

- `.when(condition, |el| ...)` and `.when_some(option, |el, value| ...)` come from
  `gpui::prelude::*`.
- Event handlers must be `'static`. Copy or clone the values they use before `move`
  (`let checked = self.checked;`).
- `px()` takes an `f32`: `px(16.)`, not `px(16)`.
- Set `text_color` and `text_size` on the root. Children inherit them.
- A component method named like a `Styled` method (`Button::size`) hides it. Avoid new
  names that clash with `Styled` unless shadcn uses that name.
- Wrapped text needs a width that GPUI knows before it lays the text out. When GPUI measures
  text without such a width, it measures one long line. The box then comes out a line too
  short, or the text is painted past its box. This applies to every box that holds text
  that can wrap (a description, a title, content):
  - Give an overlay panel a pixel width, not a percentage:
    `.w(max_width.min(viewport_width))`, not `.w_full().max_w(max_width)`. See
    `src/components/alert_dialog.rs`.
  - A text column next to an icon or media in a flex row gets `.flex_1().min_w_0()`.
    Without `min_w_0` the column cannot be narrower than its unwrapped text. See
    `src/components/alert.rs`.
  - A text column in a flex column with `items_center` gets `.w_full()`, so its width does
    not depend on its text.
  - Content whose height animates keeps an explicit height once it is open: its measured
    height, updated when it changes by 1px or more. See `src/components/accordion.rs`.
- A box sized only by a percent width and `aspect_ratio` (`w_full()` and
  `style().aspect_ratio = Some(1.)`) is measured 0px high when GPUI sizes its parent. The
  parent comes out too short and the box is painted past it. Give such a box a pixel size,
  computed from the parent width. See `oriented_metrics` in `src/components/attachment.rs`.
- GPUI test windows do not reproduce every text measuring problem. For a layout with wrapped
  text, also check the demo page in the real app. A test can count the lines of a
  `StyledText` with `text.layout().wrapped_text()` and compare them with the same text in
  a box of the same width. See `description_wraps_inside_a_default_dialog` in
  `tests/interaction/alert_dialog.rs`.

## Tests

Every case in the spec has at least one test. The spec names it. Pick the cheapest kind that
proves the case:

| The case is about | Test kind | Where |
|---|---|---|
| A setter or a default value | Unit: build the component, assert the private fields | `#[cfg(test)] mod tests` in the component file |
| The colors of a variant | Unit: call the colors function with `Theme::light()`, assert the tokens of every variant | Same |
| A size, a padding, a fixed width or height | Layout: render in a test window, measure the bounds | `tests/interaction/<component>.rs` |
| A click, a toggle, a disabled state, keyboard input, open and close | Interaction: render in a test window, simulate input, assert the handler calls | `tests/interaction/<component>.rs` |
| A demo example | Rendered in light and dark by `renders_every_page_in_both_themes` | Demo crate, nothing to add |
| Pure decoration (padding, radius, font weight) that no test above can check | Visual: compare the demo page with the shadcn page | Nothing to add |

Do not test GPUI itself, the colors of pixels, or what the compiler already checks. A test
cannot reach an element inside a component. To check an inner part (the width of a progress
indicator), compute the number in a pure function (`fn fraction(value: f32) -> f32`) and
unit-test it. State that only a demo example has (a timer) needs no test.
Name tests after the behavior: `disabled_switch_ignores_clicks`, `small_button_is_32px_high`.

Unit test of the variant colors:

```rust
#[test]
fn variant_colors_use_theme_tokens() {
    let theme = Theme::light();
    let cases = [
        (AlertVariant::Default, theme.card_foreground, theme.muted_foreground),
        (AlertVariant::Destructive, theme.destructive, theme.destructive.opacity(0.9)),
    ];
    for (variant, title, description) in cases {
        let actual = colors(variant, &theme);
        assert_eq!((actual.foreground, actual.description), (title, description), "{variant:?}");
    }
}
```

The window tests of a component go in `tests/interaction/<component>.rs`, declared with
`mod <component>;` in `tests/interaction/main.rs`. All of them build into one test binary.
The shared helpers are in `tests/interaction/support.rs`; import them with
`use crate::support::{...};`.

Layout test. Use `measure` from `support.rs` and import what the test uses (`ButtonSize`
here):

```rust
#[gpui::test]
fn small_button_is_28px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Button::new().size(ButtonSize::Small).child("Go").into_any_element()
    });
    assert_eq!(size.height, px(28.));
}
```

Interaction tests use `open_window`, `target` and `click` from `tests/interaction/support.rs`.
Copy `button_click_calls_handler` and `disabled_button_ignores_clicks` for every clickable
component. Copy `clicking_trigger_reports_new_value` for every controlled value.

## Verify

All of these must pass without warnings. If you changed the demo too, also run the checks
of the root `AGENTS.md`.

```sh
cargo fmt -p rustcn
cargo clippy -p rustcn --all-targets
cargo test -p rustcn
```
