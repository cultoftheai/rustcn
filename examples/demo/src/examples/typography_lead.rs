use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn typography_lead() -> impl IntoElement {
    markup! {
        <Typography variant={TypographyVariant::Lead} w_full>
            "A modal dialog that interrupts the user with important content and expects a response."
        </Typography>
    }
}
