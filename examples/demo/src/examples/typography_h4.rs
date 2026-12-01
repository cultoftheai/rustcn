use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn typography_h4() -> impl IntoElement {
    markup! {
        <Typography variant={TypographyVariant::H4}>
            "People stopped telling jokes"
        </Typography>
    }
}
