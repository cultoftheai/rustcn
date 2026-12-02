---
title: Drawer
description: A drawer component for GPUI.
---

<ComponentPreview name="drawer_demo" />

## Usage

```rust
use rustcn::{Button, ButtonVariant, Drawer, DrawerFooter};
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
        <Drawer
            open={self.open}
            title="Are you absolutely sure?"
            description="This action cannot be undone."
            footer=<DrawerFooter>
                <Button>"Submit"</Button>
                <Button variant={ButtonVariant::Outline} on:click={cx.listener(|this, _, _, cx| {
                    this.open = false;
                    cx.notify();
                })}>
                    "Cancel"
                </Button>
            </DrawerFooter>
            on_close={move |_, cx| view.update(cx, |this, cx| {
                this.open = false;
                cx.notify();
            })}
        >
            <div p_4 />
        </Drawer>
    </div>
}
```

## Composition

Use the `title`, `description` and `footer` attributes and the children to build a `Drawer`. The drawer is controlled: render it next to the `Button` that opens it, keep `open` in your view, and set it to false in `on_close`. Escape, a click outside the drawer and a swipe toward its edge call `on_close`. To close it from a button in the footer, set `open` to false in the button's `on_click`.

```rust
Drawer::new()
    .title(...)
    .description(...)
    .child(...)
    .footer(DrawerFooter::new().child(...))
```

## Custom Sizes

A vertical drawer sizes itself to its content and is at most the window height minus 96px. A side drawer is 75% of the window width, or 384px from a 640px window.

To customize the height of a vertical drawer, use the `h` and `max_h` attributes on `Drawer`.

```rust
Drawer::new().h(window.viewport_size().height * 0.5)
```

To customize the width of a side drawer, use the `w` and `max_w` attributes.

```rust
Drawer::new()
    .swipe_direction(DrawerSwipeDirection::Right)
    .w(px(384.))
```

To make a region of the drawer scrollable, give it `flex_1`, `min_h_0`, an `id` and `overflow_y_scroll`.

```rust
markup! {
    <Drawer title="..." footer=<DrawerFooter>...</DrawerFooter>>
        <div id="content" flex_1 min_h_0 overflow_y_scroll p_4>
            ...
        </div>
    </Drawer>
}
```

## Position

Use the `swipe_direction` attribute to set the side of the drawer. Values are `DrawerSwipeDirection::Up`, `DrawerSwipeDirection::Right`, `DrawerSwipeDirection::Down` and `DrawerSwipeDirection::Left`.

<ComponentPreview name="drawer_sides" />

## Swipe Handle

Use `show_swipe_handle` on `Drawer` to render a swipe handle.

<ComponentPreview name="drawer_swipe_handle" />

## Nested

Open drawers from inside another drawer. Parent drawers stay mounted and stack behind the frontmost drawer. Render each drawer next to its parent, not inside it, with its own `open` state.

<ComponentPreview name="drawer_nested" />

## Non Modal

Set `modal={false}` to allow interaction with the rest of the page while the drawer is open. Combine with `disable_pointer_dismissal` to prevent the drawer from closing on outside presses.

<ComponentPreview name="drawer_non_modal" />

## Snap Points

Use `snap_points` to snap a drawer to preset heights. `DrawerSnapPoint::Fraction` takes a fraction of the window height between 0 and 1. `DrawerSnapPoint::Height` takes a height in pixels. Snap points apply to vertical drawers.

<ComponentPreview name="drawer_snap_points" />

## Responsive

You can combine the `Dialog` and `Drawer` components to create a responsive dialog. This renders a `Dialog` component on wide windows and a `Drawer` on narrow ones.

<ComponentPreview name="drawer_dialog" />

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `Drawer::id` | `impl Into<ElementId>` | call site |
| `Drawer::open` | `bool` | `false` |
| `Drawer::swipe_direction` | `DrawerSwipeDirection` | `Down` |
| `Drawer::show_swipe_handle` | `bool` | `false` |
| `Drawer::modal` | `bool` | `true` |
| `Drawer::disable_pointer_dismissal` | `bool` | `false` |
| `Drawer::snap_points` | `impl IntoIterator<Item = DrawerSnapPoint>` | empty |
| `Drawer::title` | `impl IntoElement` | - |
| `Drawer::description` | `impl IntoElement` | - |
| `Drawer::footer` | `DrawerFooter` | - |
| `Drawer::on_close` | `impl Fn(&mut Window, &mut App) + 'static` | - |

`Drawer` takes children, shown between the header and the footer, and style attributes, applied to the panel. `DrawerFooter` takes children and style attributes.
