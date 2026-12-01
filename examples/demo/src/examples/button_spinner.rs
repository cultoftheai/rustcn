use gpui::{IntoElement, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn button_spinner() -> impl IntoElement {
    markup! {
        <div flex gap_2>
            <Button variant={ButtonVariant::Outline} disabled=true spinner_start=<Spinner />>
                "Generating"
            </Button>
            <Button variant={ButtonVariant::Secondary} disabled=true spinner_end=<Spinner />>
                "Downloading"
            </Button>
        </div>
    }
}
