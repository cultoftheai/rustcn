use gpui::{Context, IntoElement, Render, Window, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct ToggleText {
    italic: bool,
}

impl ToggleText {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { italic: false }
    }
}

impl Render for ToggleText {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let italic = cx.entity();
        markup! {
            <Toggle
                icon={IconName::Italic}
                pressed={self.italic}
                on_change={move |pressed, _, cx| italic.update(cx, |this, cx| {
                    this.italic = pressed;
                    cx.notify();
                })}
            >
                "Italic"
            </Toggle>
        }
    }
}
