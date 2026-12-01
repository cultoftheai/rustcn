use gpui::{Context, IntoElement, Render, Window, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct ToggleSizes {
    small: bool,
    medium: bool,
    large: bool,
}

impl ToggleSizes {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            small: false,
            medium: false,
            large: false,
        }
    }
}

impl Render for ToggleSizes {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let small = cx.entity();
        let medium = cx.entity();
        let large = cx.entity();
        markup! {
            <div flex flex_wrap items_center gap_2>
                <Toggle
                    variant={ToggleVariant::Outline}
                    size={ToggleSize::Small}
                    pressed={self.small}
                    on_change={move |pressed, _, cx| small.update(cx, |this, cx| {
                        this.small = pressed;
                        cx.notify();
                    })}
                >
                    "Small"
                </Toggle>
                <Toggle
                    variant={ToggleVariant::Outline}
                    size={ToggleSize::Default}
                    pressed={self.medium}
                    on_change={move |pressed, _, cx| medium.update(cx, |this, cx| {
                        this.medium = pressed;
                        cx.notify();
                    })}
                >
                    "Default"
                </Toggle>
                <Toggle
                    variant={ToggleVariant::Outline}
                    size={ToggleSize::Large}
                    pressed={self.large}
                    on_change={move |pressed, _, cx| large.update(cx, |this, cx| {
                        this.large = pressed;
                        cx.notify();
                    })}
                >
                    "Large"
                </Toggle>
            </div>
        }
    }
}
