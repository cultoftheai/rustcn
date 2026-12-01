use gpui::{IntoElement, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn toast_types() -> impl IntoElement {
    markup! {
        <div flex flex_wrap gap_2>
            <Button
                variant={ButtonVariant::Outline}
                on_click={|_, _, cx| {
                    Toaster::add(Toast::new().description("Event has been created."), cx);
                }}
            >
                "Default"
            </Button>
            <Button
                variant={ButtonVariant::Outline}
                on_click={|_, _, cx| {
                    Toaster::add(
                        Toast::new()
                            .kind(ToastKind::Success)
                            .description("Event has been created."),
                        cx,
                    );
                }}
            >
                "Success"
            </Button>
            <Button
                variant={ButtonVariant::Outline}
                on_click={|_, _, cx| {
                    Toaster::add(
                        Toast::new()
                            .kind(ToastKind::Info)
                            .description("Arrive 10 minutes before the event."),
                        cx,
                    );
                }}
            >
                "Info"
            </Button>
            <Button
                variant={ButtonVariant::Outline}
                on_click={|_, _, cx| {
                    Toaster::add(
                        Toast::new()
                            .kind(ToastKind::Warning)
                            .description("The event cannot start before 8:00 AM."),
                        cx,
                    );
                }}
            >
                "Warning"
            </Button>
            <Button
                variant={ButtonVariant::Outline}
                on_click={|_, _, cx| {
                    Toaster::add(
                        Toast::new()
                            .kind(ToastKind::Error)
                            .description("The event could not be created."),
                        cx,
                    );
                }}
            >
                "Error"
            </Button>
        </div>
    }
}
