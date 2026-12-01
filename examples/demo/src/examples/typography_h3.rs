use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn typography_h3() -> impl IntoElement {
    markup! {
        <Typography variant={TypographyVariant::H3}>
            "The Joke Tax"
        </Typography>
    }
}
