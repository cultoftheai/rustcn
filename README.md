# rsmarkup

`rsmarkup` brings JSX-like markup to [GPUI](https://www.gpui.rs/), the UI framework behind Zed.
The `markup!` macro is a thin proc macro: it turns markup into the same GPUI builder chains you
would write by hand, so there is no runtime and no virtual DOM. `rustcn` is a port of
[shadcn/ui](https://ui.shadcn.com/) components to GPUI. It does not depend on `rsmarkup`, but
works well with it.

## Workspace

| Path | Package | What it is |
|---|---|---|
| `crates/rsmarkup_macros` | `rsmarkup_macros` | The `markup!` proc macro (parser + codegen). Use `rsmarkup` instead. |
| `crates/rsmarkup` | `rsmarkup` | Re-exports `markup!` and provides `Fragment`. Depend on this one. |
| `crates/rustcn` | `rustcn` | shadcn components: Button, Badge, Card, Separator, Label, Input, Checkbox, Switch, Alert, Progress, Dialog, and the theme. |
| `examples/demo` | `rsmarkup_demo` | A docs app modelled on the shadcn/ui docs: live examples, usage and API reference per component. See [AGENTS.md](AGENTS.md) to document a component. |

## Syntax

| Markup | Expansion |
|---|---|
| `<Button>` / `<div>` | `Button::new()` / `div()` |
| `size={ButtonSize::Large}` | `.size(ButtonSize::Large)` |
| `label="Save"` | `.label("Save")` |
| `flex gap_2` | `.flex().gap_2()` |
| `{disabled}` | `.disabled(disabled)` |
| `on_mouse_down={MouseButton::Left, handler}` | `.on_mouse_down(MouseButton::Left, handler)` |
| `on:click={handler}` | `.on_click(handler)` |
| `footer=<Button>"Ok"</Button>` / `footer=<>..</>` | `.footer(Button::new().child("Ok"))` / `.footer(Fragment)` |
| `"text"` / `{expr}` / `{..iter}` | `.child("text")` / `.child(expr)` / `.children(iter)` |
| `if` / `if let` / `for` / `match` | conditional and repeated children |

Attributes are applied first, then children, both in source order. The macro does not know
any component: `rustc` checks every method, and errors point at your tokens.
See [docs/markup-syntax.md](docs/markup-syntax.md) for the full contract.

## Example

```rust
use gpui::{ClickEvent, Context, IntoElement, Render, Window, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

struct Counter {
    count: usize,
}

impl Counter {
    fn increment(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.count += 1;
        cx.notify();
    }
}

impl Render for Counter {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        markup! {
            <Card w_80>
                <CardHeader>
                    <CardTitle>"Counter"</CardTitle>
                    <CardDescription>{format!("Clicked {} times", self.count)}</CardDescription>
                </CardHeader>
                <CardFooter gap_2>
                    <Button on_click={cx.listener(Self::increment)}>"Click"</Button>
                    if self.count > 10 {
                        <Badge variant={BadgeVariant::Destructive}>"That is a lot"</Badge>
                    }
                </CardFooter>
            </Card>
        }
    }
}
```

Call `rustcn::init(cx)` once at startup. It installs the light theme and the key bindings
used by `Input`.

## Theme switching

The theme is a GPUI global (`rustcn::Theme`) with the shadcn zinc tokens. Components read it
with `cx.theme()` (from the `ActiveTheme` trait) every time they render.
`Theme::toggle(cx)` or `Theme::set_mode(ThemeMode::Dark, cx)` replaces the global and
refreshes all windows, so the whole UI re-themes at once. Use `cx.theme()` in your own views
for page colors, as the demo does for its background and text.

## Commands

```sh
cargo test --workspace      # all tests
cargo run -p rsmarkup_demo  # the demo app
```

## Note on `runtime_shaders`

The workspace builds gpui with the `runtime_shaders` feature. On macOS, gpui then compiles
its Metal shaders when the app starts, so the build does not need the `metal` shader
compiler that only ships with the full Xcode. Command Line Tools are enough. Keep this
feature in the root `Cargo.toml`.
