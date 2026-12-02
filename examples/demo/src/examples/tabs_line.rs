use gpui::{Context, IntoElement, Render, SharedString, Window, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct TabsLine {
    value: SharedString,
}

impl TabsLine {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: "overview".into(),
        }
    }
}

impl Render for TabsLine {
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
                <TabsList variant={TabsListVariant::Line}>
                    <TabsTrigger value="overview">"Overview"</TabsTrigger>
                    <TabsTrigger value="analytics">"Analytics"</TabsTrigger>
                    <TabsTrigger value="reports">"Reports"</TabsTrigger>
                </TabsList>
            </Tabs>
        }
    }
}
