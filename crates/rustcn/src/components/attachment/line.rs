//! A line of text of an [`Attachment`](super::Attachment), cut with an ellipsis.

use std::{cell::Cell, rc::Rc};

use gpui::{AnyElement, App, Div, ElementId, Pixels, Window, div, prelude::*, px};

/// A line of text `line_height` high, cut with an ellipsis when it is wider than its box.
///
/// GPUI keeps the first width it measures a text that does not wrap with, and the layout of a
/// flexible column measures it narrower first. So the line stores the width of its box after
/// each layout, lays the text out with that fixed width, and draws again when it changes. The
/// first frame shows the text cut without an ellipsis.
pub(super) fn one_line(
    id: ElementId,
    text: AnyElement,
    line_height: Pixels,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let width = window
        .use_keyed_state(id, cx, |_, _| Rc::new(Cell::new(None::<Pixels>)))
        .read(cx)
        .clone();
    let measured = width.clone();
    div()
        .relative()
        .w_full()
        .min_w_0()
        .h(line_height)
        .line_height(line_height)
        .overflow_hidden()
        .on_children_prepainted(move |bounds, window, _| {
            let Some(probe) = bounds.first() else {
                return;
            };
            if width_changed(measured.get(), probe.size.width) {
                measured.set(Some(probe.size.width));
                window.request_animation_frame();
            }
        })
        .child(div().absolute().inset_0())
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .when_some(width.get(), |line, width| line.w(width))
                .truncate()
                .child(text),
        )
}

/// Whether the box width moved by half a pixel or more. Smaller differences come from pixel
/// snapping, and following them would redraw forever.
fn width_changed(stored: Option<Pixels>, measured: Pixels) -> bool {
    stored.is_none_or(|stored| (stored - measured).abs() >= px(0.5))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapping_does_not_change_the_width() {
        assert!(width_changed(None, px(120.)));
        assert!(!width_changed(Some(px(120.)), px(120.2)));
        assert!(width_changed(Some(px(120.)), px(94.)));
    }
}
