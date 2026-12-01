use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn typography_h1() -> impl IntoElement {
    markup! {
        <Typography variant={TypographyVariant::H1} w_full text_center>
            "Taxing Laughter: The Joke Tax Chronicles"
        </Typography>
    }
}
