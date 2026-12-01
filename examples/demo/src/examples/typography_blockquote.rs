use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn typography_blockquote() -> impl IntoElement {
    markup! {
        <Typography variant={TypographyVariant::Blockquote} w_full mt_6>
            "\"After all,\" he said, \"everyone enjoys a good joke, so it's only fair that they should pay for the privilege.\""
        </Typography>
    }
}
