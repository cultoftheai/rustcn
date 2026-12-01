use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn typography_large() -> impl IntoElement {
    markup! {
        <Typography variant={TypographyVariant::Large}>
            "Are you absolutely sure?"
        </Typography>
    }
}
