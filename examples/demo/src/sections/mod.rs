//! One module per page section; stateful ones extend [`crate::app::Demo`].

mod badges;
mod buttons;
mod footer;
pub mod form;
mod header;
pub mod todos;

pub use badges::badges;
pub use footer::footer;
pub use header::header;

use gpui::{Div, FontWeight, IntoElement, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::Theme;

/// A docs-style block: a heading, a muted description and a bordered preview area.
fn section(
    title: &'static str,
    description: &'static str,
    preview: impl IntoElement,
    theme: &Theme,
) -> Div {
    markup! {
        <div flex flex_col gap_4 w_full>
            <div flex flex_col gap_1>
                <div text_size={theme.text_xl} font_weight={FontWeight::SEMIBOLD}>{title}</div>
                <div text_sm text_color={theme.muted_foreground}>{description}</div>
            </div>
            <div p_6 rounded={theme.radius_lg} border_1 border_color={theme.border}>
                {preview}
            </div>
        </div>
    }
}
