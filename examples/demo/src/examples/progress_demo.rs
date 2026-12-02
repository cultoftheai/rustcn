use std::time::Duration;

use gpui::{Context, IntoElement, Render, Window, prelude::*, relative};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct ProgressDemo {
    progress: f32,
}

impl ProgressDemo {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(500))
                .await;
            this.update(cx, |this, cx| {
                this.progress = 66.;
                cx.notify();
            })
            .ok();
        })
        .detach();
        Self { progress: 13. }
    }
}

impl Render for ProgressDemo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        markup! {
            <Progress value={self.progress} w={relative(0.6)} />
        }
    }
}
