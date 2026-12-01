use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn typography_muted() -> impl IntoElement {
    markup! {
        <Typography variant={TypographyVariant::Muted}>
            "Enter your email address."
        </Typography>
    }
}
