//! A line of text cut with an ellipsis, shared by [`Attachment`](crate::Attachment) and
//! [`TraceTitle`](crate::TraceTitle).

use std::{cell::Cell, rc::Rc};

use gpui::{AnyElement, App, Div, ElementId, Pixels, Window, div, prelude::*, px};

/// A line of text `line_height` high, cut with an ellipsis when it is wider than its box.
///
/// GPUI keeps the first width it measures a text that does not wrap with, and the layout of a
/// flexible column measures it narrower first. So the line stores the width of its box after
/// each layout, lays the text out with that fixed width, and draws again when it changes. The
/// first frame shows the text cut without an ellipsis.
pub(crate) fn one_line(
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

/// A line of text `line_height` high, as wide as its text and never wider than its box, cut with
/// an ellipsis when its box is narrower than its text.
///
/// It works around the same GPUI limit as [`one_line`]. It also stores the width of its text,
/// measured while the text is not cut, and takes that width so it can sit in a row at its own
/// width. The width of a text that changes while it is cut is only measured again once the
/// text fits.
pub(crate) fn fit_line(
    id: ElementId,
    text: Vec<AnyElement>,
    line_height: Pixels,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let state = window
        .use_keyed_state(id, cx, |_, _| Rc::new(Cell::new(FitWidths::default())))
        .read(cx)
        .clone();
    let widths = state.get();
    div()
        .relative()
        .flex()
        .min_w_0()
        .h(line_height)
        .line_height(line_height)
        .overflow_hidden()
        .when_some(widths.text, |line, text| line.w(text))
        .on_children_prepainted(move |bounds, window, _| {
            let [probe, text] = bounds.as_slice() else {
                return;
            };
            let measured = measure(state.get(), probe.size.width, text.size.width);
            if fit_changed(state.get(), measured) {
                state.set(measured);
                window.request_animation_frame();
            }
        })
        .child(div().absolute().inset_0())
        .child(
            div()
                .flex_none()
                .whitespace_nowrap()
                .when(widths.text.is_some(), |text| {
                    text.absolute().top_0().left_0()
                })
                .map(|text| match widths.cut() {
                    Some(width) => text.w(width).truncate(),
                    None => text.flex(),
                })
                .children(text),
        )
}

/// The widths a [`fit_line`] measured in its last layout.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct FitWidths {
    /// The width of the text, laid out without a width.
    text: Option<Pixels>,
    /// The width of the box of the line.
    available: Option<Pixels>,
}

impl FitWidths {
    /// The width to lay the text out with: the width of the box, when the text does not fit
    /// in it.
    fn cut(self) -> Option<Pixels> {
        match (self.text, self.available) {
            (Some(text), Some(available)) if text - available >= px(0.5) => Some(available),
            _ => None,
        }
    }
}

/// The widths after a layout. The text width is kept while the text is cut, because the text
/// is then laid out with the width of the box.
fn measure(previous: FitWidths, available: Pixels, text: Pixels) -> FitWidths {
    FitWidths {
        text: match previous.cut() {
            Some(_) => previous.text,
            None => Some(text),
        },
        available: Some(available),
    }
}

/// Whether a width of `next` moved by half a pixel or more from `previous`.
fn fit_changed(previous: FitWidths, next: FitWidths) -> bool {
    let moved = |stored: Option<Pixels>, measured: Option<Pixels>| {
        measured.is_some_and(|measured| width_changed(stored, measured))
    };
    moved(previous.text, next.text) || moved(previous.available, next.available)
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

    #[test]
    fn text_is_cut_only_when_wider_than_its_box() {
        let widths = |text: f32, available: f32| FitWidths {
            text: Some(px(text)),
            available: Some(px(available)),
        };
        assert_eq!(FitWidths::default().cut(), None);
        assert_eq!(widths(100., 100.2).cut(), None);
        assert_eq!(widths(100., 99.8).cut(), None);
        assert_eq!(widths(300., 200.).cut(), Some(px(200.)));
    }

    #[test]
    fn text_width_is_kept_while_cut() {
        let cut = FitWidths {
            text: Some(px(300.)),
            available: Some(px(200.)),
        };
        assert_eq!(measure(cut, px(180.), px(200.)).text, Some(px(300.)));
        assert_eq!(measure(cut, px(180.), px(200.)).available, Some(px(180.)));
        let fits = FitWidths {
            text: Some(px(100.)),
            available: Some(px(150.)),
        };
        assert_eq!(measure(fits, px(150.), px(120.)).text, Some(px(120.)));
    }

    #[test]
    fn snapping_does_not_change_the_fit() {
        let widths = FitWidths {
            text: Some(px(120.)),
            available: Some(px(80.)),
        };
        let snapped = FitWidths {
            text: Some(px(120.2)),
            available: Some(px(80.3)),
        };
        assert!(!fit_changed(widths, snapped));
        assert!(fit_changed(FitWidths::default(), widths));
    }
}
