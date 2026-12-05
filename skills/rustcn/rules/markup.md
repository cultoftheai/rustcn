# Markup and State

## Contents

- How `markup!` expands
- Text children
- Slots
- Control flow and lists
- Ids in loops
- Stateless functions and stateful views
- Controlled components
- Text input state
- Split a view into region helpers

---

## How `markup!` expands

`markup!` turns markup into the builder chain you could write by hand. Elements are
constructor calls, attributes are method calls, children are `.child()` calls.

| Markup | Expands to |
|---|---|
| `<Button>"Go"</Button>` | `Button::new().child("Go")` |
| `<div flex gap_2>` (flag) | `div().flex().gap_2()` |
| `variant={ButtonVariant::Outline}` | `.variant(ButtonVariant::Outline)` |
| `placeholder="Search"`, `multiple=true` (literal) | `.placeholder("Search")`, `.multiple(true)` |
| `{disabled}` (shorthand) | `.disabled(disabled)` |
| `on_mouse_down={MouseButton::Left, handler}` | `.on_mouse_down(MouseButton::Left, handler)` |
| `on:click={handler}` | `.on_click(handler)` |
| `trigger=<Button>"Open"</Button>` (slot) | `.trigger(Button::new().child("Open"))` |
| `{..items}` (spread) | `.children(items)` |

Every attribute must be a real method of the element. A typo is a compile error, not an ignored
prop. `div` comes from `gpui::div`, so import it.

---

## Text children

Text is a string literal or an expression in braces.

**Incorrect:**

```rust
<Button>Save</Button>
<div>Count: self.count</div>
```

**Correct:**

```rust
<Button>"Save"</Button>
<div>"Count: " {self.count.to_string()}</div>
<div>{format!("{} items", items.len())}</div>
```

---

## Slots

A part that sits at a fixed place in its parent is a slot setter, not a child. The shadcn
part names map to slot attributes:

| shadcn | rustcn |
|---|---|
| `<DialogTitle>`, `<DialogDescription>`, `<DialogFooter>` | `title="..."`, `description="..."`, `footer=<DialogFooter>...</DialogFooter>` |
| `<AlertTitle>`, `<AlertDescription>`, icon child | `title=`, `description=`, `icon={Icon::new(...)}` |
| `<SelectTrigger>` | `trigger=<SelectTrigger w_full />` |
| `<DropdownMenuTrigger>`, `<PopoverTrigger>`, `<TooltipTrigger>` | `trigger=<Button>...</Button>` |
| `<AvatarImage>` + `<AvatarFallback>` | `image="..."`, `fallback="CN"` |
| `<Sidebar>` inside `<SidebarProvider>` | `sidebar=<Sidebar>...</Sidebar>` |

A slot takes an element. Pass a fragment `<>...</>` for several elements in a row.

```rust
<Tooltip trigger=<Button variant={ButtonVariant::Outline}>"Hover"</Button>>
    "Add to library"
</Tooltip>
```

---

## Control flow and lists

`if`, `if let`, `for` and `match` work inside markup. Prefer them to building vectors by hand.

```rust
<div flex flex_col gap_2>
    if self.items.is_empty() {
        <Empty>...</Empty>
    } else {
        for (ix, item) in self.items.iter().enumerate() {
            <Item id={("item", ix)}>...</Item>
        }
    }
</div>
```

When rows are built by a helper, collect them and spread them:

```rust
let rows: Vec<AnyElement> = self.rows.iter().enumerate().map(|(ix, row)| row_view(ix, row)).collect();
markup! { <TableBody>{..rows}</TableBody> }
```

---

## Ids in loops

Clickable and hoverable components (`Button`, `Checkbox`, `Switch`, `TableRow`,
`SidebarMenuButton`, `DropdownMenuItem`, ...) take their element id from the line that creates
them. Every iteration of a loop has the same line, so the ids collide: hover and click state
leak between rows.

**Incorrect:**

```rust
for item in &self.items {
    <Button>{item.name.clone()}</Button>
}
```

**Correct:**

```rust
for (ix, item) in self.items.iter().enumerate() {
    <Button id={("item", ix)}>{item.name.clone()}</Button>
}
```

The index must be a `usize`: `("row", ix)` converts to an `ElementId` for `usize`, not for
`i32`. Write `for ix in 0..12usize` when the range has no other type hint.

A styled `div` with `hover`, `active` or `on:click` needs `id=` too, or the method does not
exist.

---

## Stateless functions and stateful views

- Markup without state is a function: `fn stats() -> impl IntoElement`. Take `cx: &App` if it
  reads the theme.
- A screen with state (open flags, selected values, input text, timers) is a view: a struct with
  `impl Render`, created once with `cx.new(|cx| Screen::new(window, cx))` and kept. Never
  create a view or an entity inside `render`.

```rust
pub struct Settings {
    notifications: bool,
}

impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <Switch
                checked={self.notifications}
                on_change={move |checked, _, cx| view.update(cx, |this, cx| {
                    this.notifications = checked;
                    cx.notify();
                })}
            />
        }
    }
}
```

---

## Controlled components

Components never store their value. The view stores it, passes it in, and updates it in the
callback. Forgetting `cx.notify()` leaves the screen stale.

| Component | Value | Callback |
|---|---|---|
| `Checkbox`, `Switch`, `Toggle` | `checked` / `pressed` | `on_change(bool, window, cx)` |
| `Select`, `RadioGroup`, `Tabs`, `ToggleGroup`, `Slider`, `Combobox`, `Accordion` | `value` | `on_change(value, window, cx)` |
| `DropdownMenu`, `Popover`, `ContextMenu`, `SidebarProvider`, `TraceCollapsible` | `open` | `on_open_change(bool, window, cx)` |
| `Collapsible` | `open` on `CollapsibleTrigger` and `CollapsibleContent` | `on_open_change(bool, window, cx)` on `CollapsibleTrigger` |
| `Dialog`, `AlertDialog`, `Sheet`, `Drawer`, `CommandDialog` | `open` | `on_close(window, cx)` |

Callbacks must be `'static`. Clone the entity (`let view = cx.entity();`) once per callback
before `markup!`, and use `cx.listener(...)` for a `Button` or `div` click on the view itself:

```rust
<Button on:click={cx.listener(|this, _, _, cx| {
    this.open = true;
    cx.notify();
})}>
    "Open"
</Button>
```

---

## Text input state

`Input`, `Textarea`, `InputGroupInput`, `InputGroupTextarea` and `InputOtp` keep their text, caret
and focus in an entity. Create it in `new`, pass a reference, read it with `.read(cx).text()`.

```rust
pub struct Login {
    email: Entity<InputState>,
}

impl Login {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self { email: cx.new(InputState::new) }
    }
}

// In render:
<Input state={&self.email} placeholder="m@example.com" />
```

To react to typing or Enter, subscribe once in `new`:
`cx.subscribe(&textarea, |this, _, event, cx| match event { TextareaEvent::Change => cx.notify(), TextareaEvent::Submit => this.send(cx) })`,
and keep the `Subscription` in a field.

---

## Split a view into region helpers

A screen's `render` lists its regions; each region is a helper. Long single `markup!` blocks
are hard to read and to change.

Call region helpers inline, inside the `markup!` block. A helper that takes `cx: &mut Context<Self>`
and returns `impl IntoElement` keeps `cx` borrowed for as long as you hold its result (Rust
2024 captures the borrow). Storing it in a `let` and then calling `cx.theme()` fails to compile.
If you need to store it, return a concrete type (`Div`, `Card`, `AnyElement` with
`.into_any_element()`) instead.

```rust
impl Render for Dashboard {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        markup! {
            <div flex flex_col flex_1 min_h_0>
                {self.header(cx)}
                {self.stats(window, cx)}
                {self.recent_sales(cx)}
            </div>
        }
    }
}
```
