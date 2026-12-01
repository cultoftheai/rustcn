use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn toast_demo() -> impl IntoElement {
    markup! {
        <Button
            variant={ButtonVariant::Outline}
            on_click={|_, _, cx| {
                Toaster::add(
                    Toast::new()
                        .title("Event created")
                        .description("Sunday, December 3 at 9:00 AM")
                        .action("Undo", |id, _, cx| Toaster::close(id, cx)),
                    cx,
                );
            }}
        >
            "Show Toast"
        </Button>
    }
}
