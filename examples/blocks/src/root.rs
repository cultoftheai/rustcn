//! The window root: the page background, text color and font around the block.

use gpui::{AnyView, Context, IntoElement, Render, Window, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use crate::blocks::BlockFactory;

/// The root view of a block window.
pub struct Root {
    block: AnyView,
}

impl Root {
    /// Creates the block view with `factory`.
    pub fn new(factory: BlockFactory, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            block: factory(window, cx),
        }
    }
}

impl Render for Root {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        markup! {
            <div
                size_full
                flex
                flex_col
                bg={theme.background}
                text_color={theme.foreground}
                font_family={theme.font_sans.clone()}
            >
                {self.block.clone()}
                <Toaster />
            </div>
        }
    }
}
