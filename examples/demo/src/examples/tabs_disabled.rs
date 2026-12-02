use gpui::{Context, IntoElement, Render, SharedString, Window, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct TabsDisabled {
    value: SharedString,
}

impl TabsDisabled {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: "home".into(),
        }
    }
}

impl Render for TabsDisabled {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Tabs
                value={self.value.clone()}
                on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                    this.value = value;
                    cx.notify();
                })}
            >
                <TabsList>
                    <TabsTrigger value="home">"Home"</TabsTrigger>
                    <TabsTrigger value="settings" disabled=true>"Disabled"</TabsTrigger>
                </TabsList>
            </Tabs>
        }
    }
}
