use std::time::Duration;

use gpui::{IntoElement, SharedString, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn toast_promise() -> impl IntoElement {
    markup! {
        <Button
            variant={ButtonVariant::Outline}
            on_click={|_, _, cx| {
                let task = cx.spawn(async move |cx| {
                    cx.background_executor().timer(Duration::from_secs(2)).await;
                    Ok::<_, ()>(SharedString::from("Event"))
                });
                Toaster::promise(
                    task,
                    "Creating event…",
                    |name| format!("{name} created.").into(),
                    |_| "Could not create event.".into(),
                    cx,
                );
            }}
        >
            "Create Event"
        </Button>
    }
}
