//! The width of a wrapping [`CodeBlockContent`](super::CodeBlockContent), measured after
//! each layout.

use std::{cell::Cell, rc::Rc};

use gpui::{App, Div, ElementId, Pixels, Window, div, prelude::*, px};

/// The width of the box of a wrapping content.
///
/// GPUI keeps the first size it measures a wrapping text with, and the layout of a flexible
/// column can measure it at its narrowest first: next to a wide sibling, a wrapped line then
/// comes out one character wide and the block thousands of pixels high. So a wrapping content
/// stores the width of its box after each layout, lays its lines out at that fixed width, and
/// draws again when it changes.
pub(super) struct WrapWidth(Rc<Cell<Option<Pixels>>>);

impl WrapWidth {
    /// The width stored for the content `id`.
    pub(super) fn of(id: &ElementId, window: &mut Window, cx: &mut App) -> Self {
        let key = ElementId::NamedChild(Box::new(id.clone()), "wrap-width".into());
        let width = window
            .use_keyed_state(key, cx, |_, _| Rc::new(Cell::new(None::<Pixels>)))
            .read(cx)
            .clone();
        Self(width)
    }

    /// The width of the box after the last layout, if there was one.
    pub(super) fn get(&self) -> Option<Pixels> {
        self.0.get()
    }

    /// Adds a probe that fills `content` and stores its width after each layout.
    pub(super) fn track(self, content: Div) -> Div {
        let width = self.0;
        content
            .relative()
            .on_children_prepainted(move |bounds, window, _| {
                let Some(probe) = bounds.first() else {
                    return;
                };
                if width_changed(width.get(), probe.size.width) {
                    width.set(Some(probe.size.width));
                    window.request_animation_frame();
                }
            })
            .child(div().absolute().inset_0())
    }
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
        assert!(width_changed(None, px(446.)));
        assert!(!width_changed(Some(px(446.)), px(446.3)));
        assert!(width_changed(Some(px(446.)), px(300.)));
    }
}
