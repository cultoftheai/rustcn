---
title: Dialog
description: A window overlaid on either the primary window or another dialog window, rendering the content underneath inert.
---

<ComponentPreview name="dialog_demo" />

## Usage

```rust
use rustcn::{Button, ButtonVariant, Dialog};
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
        <Dialog
            open={self.open}
            title="Are you absolutely sure?"
            description="This action cannot be undone. This will permanently delete your account and remove your data from our servers."
            on_close={move |_, cx| view.update(cx, |this, cx| {
                this.open = false;
                cx.notify();
            })}
        />
    </div>
}
```

## Composition

Use the `title`, `description` and `footer` attributes and the children to build a `Dialog`. The dialog is controlled: render it next to the `Button` that opens it, keep `open` in your view, and set it to false in `on_close`. The close button, Escape and a click outside the dialog call `on_close`.

```rust
Dialog::new()
    .title(...)
    .description(...)
    .child(...)
    .footer(DialogFooter::new().child(...))
```

## Custom Close Button

Replace the default close control with your own button.

<ComponentPreview name="dialog_close_button" />

## No Close Button

Use `show_close_button={false}` to hide the close button.

<ComponentPreview name="dialog_no_close_button" />

## Sticky Footer

Keep actions visible while the content scrolls.

<ComponentPreview name="dialog_sticky_footer" />

## Scrollable Content

Long content can scroll while the header stays in view.

<ComponentPreview name="dialog_scrollable_content" />

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `Dialog::id` | `impl Into<ElementId>` | call site |
| `Dialog::open` | `bool` | `false` |
| `Dialog::show_close_button` | `bool` | `true` |
| `Dialog::title` | `impl IntoElement` | - |
| `Dialog::description` | `impl IntoElement` | - |
| `Dialog::footer` | `DialogFooter` | - |
| `Dialog::on_close` | `impl Fn(&mut Window, &mut App) + 'static` | - |
| `DialogFooter::show_close_button` | `bool` | `false` |

`Dialog` takes children, shown between the header and the footer, and style attributes, applied to the panel. `DialogFooter` takes children and style attributes.
