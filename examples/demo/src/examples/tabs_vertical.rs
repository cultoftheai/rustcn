use gpui::{Context, IntoElement, Render, SharedString, Window, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct TabsVertical {
    value: SharedString,
}

impl TabsVertical {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: "account".into(),
        }
    }
}

impl Render for TabsVertical {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Tabs
                orientation={TabsOrientation::Vertical}
                value={self.value.clone()}
                on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                    this.value = value;
                    cx.notify();
                })}
            >
                <TabsList>
                    <TabsTrigger value="account">"Account"</TabsTrigger>
                    <TabsTrigger value="password">"Password"</TabsTrigger>
                    <TabsTrigger value="notifications">"Notifications"</TabsTrigger>
                </TabsList>
            </Tabs>
        }
    }
}
