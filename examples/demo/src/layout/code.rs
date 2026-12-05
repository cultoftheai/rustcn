//! Code blocks: monospaced, on the code surface color, with a copy button.

use gpui::{
    Context, Div, Hsla, Pixels, ScrollHandle, SharedString, Stateful, StyledText, div, hsla,
    prelude::*, px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use super::highlight::Palette;
use crate::docs::Docs;

/// The background of code blocks, the `--code` color of the shadcn docs.
pub fn code_background(theme: &Theme) -> Hsla {
    match theme.mode() {
        ThemeMode::Light => hsla(0., 0., 0.98, 1.),
        ThemeMode::Dark => hsla(0., 0., 0.09, 1.),
    }
}

/// Keeps a scrolling code container from also scrolling the page. Wheel movement is limited
/// to its own axis and horizontal movement stays in the code. Vertical movement stays in the
/// code tracked by `vertical` until the code is at its top or bottom edge: scrolling further in
/// that direction scrolls the page. Without `vertical`, vertical movement scrolls the page.
///
/// GPUI runs the container's own scrolling before this listener, so the offset read here
/// already includes the wheel movement.
pub fn contain_scroll(
    mut container: Stateful<Div>,
    vertical: Option<ScrollHandle>,
) -> Stateful<Div> {
    container.style().restrict_scroll_to_axis = Some(true);
    container.on_scroll_wheel(move |event, window, cx| {
        let delta = event.delta.pixel_delta(window.line_height());
        let horizontal = delta.x.abs() > delta.y.abs();
        let scrolls_code = vertical
            .as_ref()
            .is_some_and(|handle| !was_at_vertical_edge(handle, delta.y));
        if horizontal || scrolls_code {
            cx.stop_propagation();
        }
    })
}

/// Whether the code tracked by `handle` was already at the edge it is scrolled towards before
/// the wheel moved it by `delta_y`.
fn was_at_vertical_edge(handle: &ScrollHandle, delta_y: Pixels) -> bool {
    let tolerance = px(0.5);
    let before = handle.offset().y - delta_y;
    let bottom = -handle.max_offset().height;
    let at_bottom = delta_y < px(0.) && before <= bottom + tolerance;
    let at_top = delta_y > px(0.) && before >= -tolerance;
    at_bottom || at_top
}

/// The width kept free at the right of scrolling code, so the end of every line can scroll
/// out from under the copy button.
const COPY_BUTTON_ROOM: f32 = 80.;

/// Monospaced, unwrapped, syntax-highlighted lines of code.
pub fn code_text(code: impl Into<SharedString>, theme: &Theme) -> Div {
    let code: SharedString = code.into();
    let palette = Palette::for_mode(theme.mode());
    let highlights = palette.highlights(&code);
    markup! {
        <div
            px_4
            py_3p5
            font_family={theme.font_mono.clone()}
            text_size={px(13.)}
            line_height={px(22.)}
            whitespace_nowrap
            text_color={palette.text}
        >
            {StyledText::new(code).with_highlights(highlights)}
        </div>
    }
}

/// Code in a horizontally scrolling `container`, under a copy button. The container lays the
/// code out at the size of its lines, so that long code is larger than the container and scrolls.
pub fn scrolling_code(
    container: Stateful<Div>,
    code: impl Into<SharedString>,
    theme: &Theme,
) -> Stateful<Div> {
    container
        .flex()
        .items_start()
        .child(code_text(code, theme).flex_none().pr(px(COPY_BUTTON_ROOM)))
}

impl Docs {
    /// A standalone code block with a copy button in its top-right corner.
    pub(crate) fn render_code_block(
        &self,
        ix: usize,
        code: SharedString,
        cx: &Context<Self>,
    ) -> Div {
        let scroller = div().id(("code", ix)).overflow_x_scroll();
        let scroller = scrolling_code(scroller, code.clone(), cx.theme());
        markup! {
            <div relative rounded_2xl overflow_hidden bg={code_background(cx.theme())}>
                {contain_scroll(scroller, None)}
                {copy_button(ix, code, code_background(cx.theme()))}
            </div>
        }
    }
}

/// A ghost button copying `text`, placed in the top-right corner of its relative parent, on a
/// `background` backdrop that hides the code scrolling under it, like `bg-code` in the shadcn
/// docs.
pub fn copy_button(ix: usize, text: SharedString, background: Hsla) -> Div {
    markup! {
        <div absolute top_0 right_0 p_1p5 pr_2 bg={background}>
            <Button
                id={("copy", ix)}
                variant={ButtonVariant::Ghost}
                size={ButtonSize::Small}
                on_click={move |_, _, cx| Docs::copy(&text, cx)}
            >
                "Copy"
            </Button>
        </div>
    }
}
