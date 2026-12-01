---
title: Toast
description: A succinct message that is displayed temporarily.
---

<ComponentPreview name="toast_demo" />

## Usage

Render one `Toaster` at the root of your window. `Toaster::add` shows a toast in it.

```rust
use rustcn::{Button, Toast, Toaster};
```

```rust
markup! {
    <div size_full>
        <Button
            on_click={|_, _, cx| {
                Toaster::add(
                    Toast::new()
                        .title("Event created")
                        .description("Sunday, December 3 at 9:00 AM"),
                    cx,
                );
            }}
        >
            "Show Toast"
        </Button>
        <Toaster />
    </div>
}
```

## Types

Set the `kind` attribute to render a status icon. The built-in renderer recognizes `ToastKind::Success`, `Info`, `Warning`, `Error` and `Loading`.

<ComponentPreview name="toast_types" />

## Action

Pass a label and a click handler with `action` to render an action.

```rust
Toaster::add(
    Toast::new()
        .title("Event created")
        .action("Undo", |id, _, cx| Toaster::close(id, cx)),
    cx,
);
```

## Promise

Use `Toaster::promise` to update one toast as an asynchronous task moves through loading, success, and error states.

<ComponentPreview name="toast_promise" />

## API Reference

`Toast` builds the data of one toast.

| Attribute | Type | Default |
| --- | --- | --- |
| `title` | `impl Into<SharedString>` | - |
| `description` | `impl Into<SharedString>` | - |
| `kind` | `ToastKind::Default \| Success \| Info \| Warning \| Error \| Loading` | `Default` |
| `action` | `impl Into<SharedString>, impl Fn(ToastId, &mut Window, &mut App)` | - |

`Toaster` draws the toasts and manages them.

| Function | Type | Description |
| --- | --- | --- |
| `Toaster::add` | `fn(Toast, &mut App) -> ToastId` | Shows a toast for 5 seconds. |
| `Toaster::close` | `fn(ToastId, &mut App)` | Removes a toast. |
| `Toaster::promise` | `fn(Task<Result<T, E>>, loading, success, error, &mut App) -> ToastId` | Shows a loading toast until the task ends. |
| `Toaster::toasts` | `fn(&App) -> Vec<ToastId>` | The open toasts, newest first. |
