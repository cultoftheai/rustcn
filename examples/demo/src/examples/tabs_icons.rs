use gpui::{Context, IntoElement, Render, SharedString, Window, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct TabsIcons {
    value: SharedString,
}

impl TabsIcons {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: "preview".into(),
        }
    }
}

impl Render for TabsIcons {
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
                    <TabsTrigger value="preview">
                        {Icon::new(IconName::AppWindow)}
                        "Preview"
                    </TabsTrigger>
                    <TabsTrigger value="code">
                        {Icon::new(IconName::Code)}
                        "Code"
                    </TabsTrigger>
                </TabsList>
            </Tabs>
        }
    }
}
