use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn typography_h2() -> impl IntoElement {
    markup! {
        <Typography variant={TypographyVariant::H2}>
            "The People of the Kingdom"
        </Typography>
    }
}
