use gpui::{Context, IntoElement, Render, Window, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct ToggleOutline {
    italic: bool,
    bold: bool,
}

impl ToggleOutline {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            italic: false,
            bold: false,
        }
    }
}

impl Render for ToggleOutline {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let italic = cx.entity();
        let bold = cx.entity();
        markup! {
            <div flex flex_wrap items_center gap_2>
                <Toggle
                    variant={ToggleVariant::Outline}
                    icon={IconName::Italic}
                    pressed={self.italic}
                    on_change={move |pressed, _, cx| italic.update(cx, |this, cx| {
                        this.italic = pressed;
                        cx.notify();
                    })}
                >
                    "Italic"
                </Toggle>
                <Toggle
                    variant={ToggleVariant::Outline}
                    icon={IconName::Bold}
                    pressed={self.bold}
                    on_change={move |pressed, _, cx| bold.update(cx, |this, cx| {
                        this.bold = pressed;
                        cx.notify();
                    })}
                >
                    "Bold"
                </Toggle>
            </div>
        }
    }
}
