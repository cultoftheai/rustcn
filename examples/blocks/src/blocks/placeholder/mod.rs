//! A placeholder block that shows the shared image and brand logos.

use gpui::{Context, IntoElement, Render, Window, div, img, prelude::*, px, svg};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const LOGOS: [&str; 3] = [
    "icons/brand/apple.svg",
    "icons/brand/google.svg",
    "icons/brand/meta.svg",
];

/// The placeholder block.
pub struct Placeholder;

impl Placeholder {
    /// Creates the block.
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self
    }
}

impl Render for Placeholder {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        markup! {
            <div size_full flex flex_col items_center justify_center gap_6 p_6 bg={theme.muted}>
                {img("images/placeholder.svg").size(px(320.))}
                <div flex gap_4>
                    for logo in LOGOS {
                        {svg().path(logo).size_6().text_color(theme.foreground)}
                    }
                </div>
            </div>
        }
    }
}
