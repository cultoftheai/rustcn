---
title: Sheet
description: Extends the Dialog component to display content that complements the main content of the screen.
---

<ComponentPreview name="sheet_demo" />

## Usage

```rust
use rustcn::{Button, ButtonVariant, Sheet};
```

```rust
markup! {
    <div>
        <Button variant={ButtonVariant::Outline} on:click={cx.listener(|this, _, _, cx| {
            this.open = true;
            cx.notify();
        })}>
            "Open"
        </Button>
        <Sheet
            open={self.open}
            title="Are you absolutely sure?"
            description="This action cannot be undone."
            on_close={move |_, cx| view.update(cx, |this, cx| {
                this.open = false;
                cx.notify();
            })}
        />
    </div>
}
```

## Composition

Use the `title`, `description` and `footer` attributes and the children to build a `Sheet`. The sheet is controlled: render it next to the `Button` that opens it, keep `open` in your view, and set it to false in `on_close`. The close button, Escape and a click outside the sheet call `on_close`. To close it from a button in the footer, set `open` to false in the button's `on_click`.

```rust
Sheet::new()
    .title(...)
    .description(...)
    .child(...)
    .footer(SheetFooter::new().child(...))
```

## Side

Use the `side` attribute to set the edge of the screen where the sheet appears. Values are `SheetSide::Top`, `SheetSide::Right`, `SheetSide::Bottom` or `SheetSide::Left`.

<ComponentPreview name="sheet_side" />

## No Close Button

Use `show_close_button={false}` to hide the close button.

<ComponentPreview name="sheet_no_close_button" />

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `Sheet::id` | `impl Into<ElementId>` | call site |
| `Sheet::open` | `bool` | `false` |
| `Sheet::side` | `SheetSide` | `SheetSide::Right` |
| `Sheet::show_close_button` | `bool` | `true` |
| `Sheet::title` | `impl IntoElement` | - |
| `Sheet::description` | `impl IntoElement` | - |
| `Sheet::footer` | `SheetFooter` | - |
| `Sheet::on_close` | `impl Fn(&mut Window, &mut App) + 'static` | - |

`Sheet` takes children, shown between the header and the footer, and style attributes, applied to the panel. `SheetFooter` takes children and style attributes.
