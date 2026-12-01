use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn typography_small() -> impl IntoElement {
    markup! {
        <Typography variant={TypographyVariant::Small}>
            "Email address"
        </Typography>
    }
}
