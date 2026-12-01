use gpui::{Context, IntoElement, Render, Window, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct ToggleDemo {
    bookmark: bool,
}

impl ToggleDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { bookmark: false }
    }
}

impl Render for ToggleDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let bookmark = cx.entity();
        markup! {
            <Toggle
                size={ToggleSize::Small}
                variant={ToggleVariant::Outline}
                icon={Icon::new(IconName::Bookmark).filled(self.bookmark)}
                pressed={self.bookmark}
                on_change={move |pressed, _, cx| bookmark.update(cx, |this, cx| {
                    this.bookmark = pressed;
                    cx.notify();
                })}
            >
                "Bookmark"
            </Toggle>
        }
    }
}
