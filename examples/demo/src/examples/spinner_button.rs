use gpui::{IntoElement, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn spinner_button() -> impl IntoElement {
    markup! {
        <div flex flex_col items_center gap_4>
            <Button disabled=true size={ButtonSize::Small} spinner_start=<Spinner />>
                "Loading..."
            </Button>
            <Button
                variant={ButtonVariant::Outline}
                disabled=true
                size={ButtonSize::Small}
                spinner_start=<Spinner />
            >
                "Please wait"
            </Button>
            <Button
                variant={ButtonVariant::Secondary}
                disabled=true
                size={ButtonSize::Small}
                spinner_start=<Spinner />
            >
                "Processing"
            </Button>
        </div>
    }
}
