---
title: Alert Dialog
description: A modal dialog that interrupts the user with important content and expects a response.
---

<ComponentPreview name="alert_dialog_demo" height="224" />

## Usage

```rust
use rustcn::{AlertDialog, Button, ButtonVariant};
```

```rust
markup! {
    <div>
        <Button variant={ButtonVariant::Outline} on:click={cx.listener(|this, _, _, cx| {
            this.open = true;
            cx.notify();
        })}>
            "Show Dialog"
        </Button>
        <AlertDialog
            open={self.open}
            title="Are you absolutely sure?"
            description="This action cannot be undone. This will permanently delete your account from our servers."
            cancel="Cancel"
            action=<Button>"Continue"</Button>
            on_close={move |_, cx| view.update(cx, |this, cx| {
                this.open = false;
                cx.notify();
            })}
        />
    </div>
}
```

## Composition

Use the `media`, `title`, `description`, `cancel` and `action` attributes to build an `AlertDialog`. The dialog is controlled: render it next to the `Button` that opens it, keep `open` in your view, and set it to false in `on_close`.

## Basic

A basic alert dialog with a title, description, and cancel and continue buttons.

<ComponentPreview name="alert_dialog_basic" height="224" />

## Small

Use `size={AlertDialogSize::Small}` to make the alert dialog smaller.

<ComponentPreview name="alert_dialog_small" height="224" />

## Media

Use the `AlertDialogMedia` component in the `media` attribute to add a media element such as an icon or image to the alert dialog.

<ComponentPreview name="alert_dialog_media" height="224" />

## Small with Media

Use `size={AlertDialogSize::Small}` to make the alert dialog smaller and the `AlertDialogMedia` component to add a media element such as an icon or image to the alert dialog.

<ComponentPreview name="alert_dialog_small_media" height="224" />

## Destructive

Use a `Button` with `variant={ButtonVariant::Destructive}` in the `action` attribute to add a destructive action button to the alert dialog.

<ComponentPreview name="alert_dialog_destructive" height="224" />

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `id` | `impl Into<ElementId>` | call site |
| `open` | `bool` | `false` |
| `size` | `AlertDialogSize::Default \| Small` | `Default` |
| `media` | `AlertDialogMedia` | - |
| `title` | `impl IntoElement` | - |
| `description` | `impl IntoElement` | - |
| `cancel` | `impl IntoElement` | - |
| `action` | `impl IntoElement` | - |
| `on_close` | `impl Fn(&mut Window, &mut App) + 'static` | - |

`AlertDialogMedia` is a 40px muted square that takes children and style attributes.
