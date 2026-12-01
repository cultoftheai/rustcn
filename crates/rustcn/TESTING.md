# Testing rustcn

How the components in `crates/rustcn` are tested: where the tests are, which kind of test
to write for a case, and the helpers that the tests use.

## Run the tests

```sh
cargo fmt -p rustcn
cargo clippy -p rustcn --all-targets
cargo test -p rustcn
```

All three must pass without warnings. If you changed a demo page or example, also run
`cargo test -p rsmarkup_demo`.

## Where the tests are

| Kind | Where | Attribute |
|---|---|---|
| Unit | `#[cfg(test)] mod tests` at the end of `src/components/<component>.rs`, or of its submodule `src/components/<component>/<part>.rs` | `#[test]` |
| Layout and interaction | `tests/interaction/<component>.rs` | `#[gpui::test]` |
| Demo examples | `examples/demo/src/main.rs` | `#[gpui::test]`, `#[test]` |

The window tests need the `test-support` feature of `gpui`. `Cargo.toml` turns it on in
`[dev-dependencies]`.

## Choose the kind of test

Every case in the spec of a component has at least one test. Pick the cheapest kind that
proves the case.

| The case is about | Test kind |
|---|---|
| A setter or a default value | Unit: build the component and assert its private fields. |
| The colors of a variant | Unit: call the colors function with `Theme::light()` and assert the tokens of every variant. |
| Logic inside the component (a state machine, an easing curve, a toggled value) | Unit: move the logic into a pure function and call it. |
| A size, a padding, a fixed width or height, a position | Layout: render in a test window and measure the bounds. |
| A click, a toggle, a disabled state, keyboard input, focus, open and close | Interaction: render in a test window, simulate input and assert the handler calls. |
| An animation | Interaction: advance the test clock and measure again. |
| Text that wraps | Layout: count the lines of the text and compare with a box of the same width. |
| A demo example | Nothing to add. The demo tests render it in light and dark mode. |
| Pure decoration (radius, font weight, shadow) | Nothing to add. Compare the demo page with the shadcn page by eye. |

Do not test:

- GPUI itself.
- The colors of pixels.
- What the compiler already checks.
- State that only a demo example has (a timer).

## Unit tests

Unit tests run without a window, so they are fast. They can read the private fields of the
component, because `mod tests` is inside its file.

Test a setter by building the component and asserting the fields:

```rust
#[test]
fn setters_store_values() {
    let item = AccordionItem::new().value("a").trigger("A").disabled(true).child("Body");
    assert_eq!(item.value, SharedString::from("a"));
    assert!(item.trigger.is_some());
    assert!(item.disabled);
    assert_eq!(item.children.len(), 1);
}
```

A test cannot reach an element inside a component. When a case depends on an inner part
(the width of a progress indicator, the chevron of an accordion item), compute the value in
a pure function and test that function. Write the cases as a table, and print the case in
the assert message:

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

## Window tests

`tests/interaction/` renders components in a GPUI test window. It is one test binary:
`main.rs` declares one module per component (`accordion.rs`, `button.rs`, …) and the shared
`support.rs`. A new component gets its own file and a `mod` line in `main.rs`. Run the tests
of one component with `cargo test -p rustcn --test interaction accordion::`.

A `#[gpui::test]` function gets a `TestAppContext`. It uses the public API of rustcn only.

### Helpers

The helpers are in `support.rs`.

| Helper | What it does |
|---|---|
| `open_window(cx, build)` | Calls `rustcn::init`, opens a window that renders what `build` returns, and returns a `VisualTestContext`. |
| `target(selector, element)` | Wraps an element in a 100 × 40 px box with a debug selector, so `click` can find it. |
| `click(cx, selector)` | Clicks the center of the element with that debug selector. |
| `measure(cx, build)` | Renders an element at its natural size and returns its size. |
| `rerender(cx)` | Refreshes the window and waits until it is idle. Use it after you change the state that `build` reads. |
| `Log<T>` | A shared `Vec` that a handler pushes to and the test reads. |

Add a helper here when two tests need the same steps.

### A click

Copy `button_click_calls_handler` and `disabled_button_ignores_clicks` for every clickable
component:

```rust
#[gpui::test]
fn button_click_calls_handler(cx: &mut TestAppContext) {
    let clicks: Log<()> = Log::default();
    let log = clicks.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "button",
            Button::new()
                .size_full()
                .on_click(move |_, _, _| log.borrow_mut().push(()))
                .child("Go"),
        )
        .into_any_element()
    });
    click(cx, "button");
    assert_eq!(clicks.borrow().len(), 1);
}
```

For a controlled value (`value` + `on_change`), log the value that `on_change` reports.
See `clicking_trigger_reports_new_value`.

### Keyboard input and focus

Focus the element first, then simulate the input. An open `AlertDialog` takes the focus
itself. See `escape_calls_on_close`.

```rust
cx.simulate_keystrokes("escape");
assert_eq!(closes.borrow().len(), 1);
```

To check focus, read `handle.is_focused(window)` in `cx.update`. See
`closing_restores_previous_focus`.

### A size

```rust
#[gpui::test]
fn small_button_is_28px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Button::new().size(ButtonSize::Small).child("Go").into_any_element()
    });
    assert_eq!(size.height, px(28.));
}
```

To compare the positions of two parts, give each part a debug selector and read
`cx.debug_bounds(selector)`. See `alert_icon_sits_left_of_title`.

### An animation

The test clock does not move by itself. Change the state, render, advance the clock with
`cx.executor().advance_clock(duration)`, and render again. Assert the size in the middle of
the animation and at its end. See `opening_item_unfolds_then_stays_open` and
`closing_dialog_fades_out_then_disappears`.

### Text that wraps

GPUI must know the width of a box before it lays out the text in it. If it does not, the
box comes out a line too short, or the text is painted past its box. To test a box with
text that wraps:

1. Keep the `TextLayout` of a `StyledText` and count its lines with
   `layout.wrapped_text().lines().count()`.
2. Render the same text in a plain `div().w(width)` and count its lines.
3. Assert that the counts are equal and that the width fits the expected column.

See `description_wraps_inside_a_default_dialog`. GPUI test windows do not reproduce every
text measuring problem, so also check the demo page in the real app.

## Demo tests

`cargo test -p rsmarkup_demo` tests the demo app and, through it, every example:

- `renders_every_page_in_both_themes` opens every page in light and dark mode, expands
  the code of every example and scrolls to the last heading.
- `every_example_is_shown_exactly_once` checks that every registered example is on exactly
  one page.

These tests find examples that panic or are not shown. They do not check how an example
looks. Run `cargo run -p rsmarkup_demo` and compare the page with the shadcn page.

## Names

Name a test after the behavior it proves: `disabled_switch_ignores_clicks`,
`small_button_is_28px_high`, `closing_item_folds_then_disappears`. Do not name it after
the method it calls.
