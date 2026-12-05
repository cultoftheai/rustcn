//! A hover state that text can follow, shared by [`Link`](crate::Link) and the link
//! [`Button`](crate::Button).
//!
//! GPUI lays text out before it knows which element the pointer is over, so a `hover` style
//! that underlines or recolors text never shows. These elements store whether they are
//! hovered and draw again when it changes, so the text is laid out with its hover style.

use gpui::{App, Div, ElementId, Entity, Stateful, Window, prelude::*};

/// Whether the element `id` is hovered, kept while the element is drawn in consecutive frames.
pub(crate) fn hover_state(id: &ElementId, window: &mut Window, cx: &mut App) -> Entity<bool> {
    window.use_keyed_state(id.clone(), cx, |_, _| false)
}

/// `element`, keeping `state` in step with its hover and drawing again when it changes.
pub(crate) fn track_hover(element: Stateful<Div>, state: Entity<bool>) -> Stateful<Div> {
    element.on_hover(move |hovered, _, cx| {
        let hovered = *hovered;
        state.update(cx, |state, cx| {
            if *state != hovered {
                *state = hovered;
                cx.notify();
            }
        })
    })
}
