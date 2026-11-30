# markup! — syntax contract

`markup!` is a thin proc macro. It turns JSX-like markup into GPUI builder chains.
It knows nothing about concrete components: it never checks if a method exists.
`rustc` does that, and errors point at the user's tokens (spans are preserved).

## Elements

| Markup | Expansion |
|---|---|
| `<Button ...>` (last path segment starts uppercase) | `Button::new()` |
| `<div ...>` (lowercase) | `div()` |
| `<ui::Card>` / `<gpui::div>` | `ui::Card::new()` / `gpui::div()` |
| `<Input ... />` | self-closing |
| `<Card>...</Card>` | paired; closing tag must match (error on the closing tag span) |

The `::new()` / `()` tokens get the span of the tag name, so `#[track_caller]`
constructors see the tag position as the caller location.

## Attributes (props) — attributes are applied first, in source order

| Markup | Expansion |
|---|---|
| `size={ButtonSize::Large}` | `.size(ButtonSize::Large)` |
| `label="Save"` / `max=10` / `checked=true` (any literal) | `.label("Save")` / `.max(10)` / `.checked(true)` |
| `flex gap_2 cursor_pointer` (bare name) | `.flex().gap_2().cursor_pointer()` |
| `{disabled}` (shorthand) | `.disabled(disabled)` |
| `on_mouse_down={MouseButton::Left, handler}` (comma list) | `.on_mouse_down(MouseButton::Left, handler)` |
| `on:click={h}` (namespaced `a:b`) | `.on_click(h)` |
| `footer=<Button>"Ok"</Button>` (slot: element value) | `.footer(Button::new().child("Ok"))` |
| `footer=<>...</>` (slot: fragment value) | `.footer(::rsmarkup::Fragment)` |

Values are opaque `syn::Expr`s: closures, `cx.listener(...)`, `move |ev, window, cx| ...` are passed through untouched.

## Children — applied after attributes, in source order

| Markup | Expansion |
|---|---|
| `"text"` | `.child("text")` |
| `{expr}` | `.child(expr)` |
| `{..iter}` | `.children(iter)` |
| `<Tag .../>` | `.child(Tag::new()...)` |
| `<>a b</>` inside an element | flattened: `.child(a).child(b)` |
| `if cond { nodes } else if c2 { nodes } else { nodes }` | conditional children (also `if let`) |
| `for pat in iter { nodes }` | one set of children per item |
| `match expr { Pat if guard => { nodes }, Pat => <Tag/>, _ => "text" }` | per-arm children |

## Roots

- One element: the expression is the builder itself (e.g. a `Div`, a `Button`).
- A fragment `<>...</>` or several root nodes: a `::rsmarkup::Fragment`
  (`Vec<AnyElement>` wrapper, `IntoIterator<Item = AnyElement>`, usable with `.children(...)` or `{..frag}`).
- Where a single element is expected (e.g. a slot `footer=<>...</>` taking `impl IntoElement`),
  a `Fragment` renders as a row: `div().flex().items_center().gap_2().children(..)`.

## Codegen

- With no control flow the output is a plain chain, exactly like the spec:
  `Button::new().variant(ButtonVariant::Primary).on_click(cx.listener(Self::save)).child("Save")`.
- With control flow the element becomes a block that rebinds a hygienic
  (`Span::mixed_site()`) local: `{ let __markup = Div::new()...; let __markup = if c { __markup.child(..) } else { __markup }; __markup }`.
  No trait (`FluentBuilder`) is required, so it works for any builder whose methods return a value.
