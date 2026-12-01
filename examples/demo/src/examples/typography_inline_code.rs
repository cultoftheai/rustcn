use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn typography_inline_code() -> impl IntoElement {
    markup! {
        <Typography variant={TypographyVariant::InlineCode}>
            "@radix-ui/react-alert-dialog"
        </Typography>
    }
}
