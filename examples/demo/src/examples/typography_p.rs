use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn typography_p() -> impl IntoElement {
    markup! {
        <Typography w_full>
            "The king, seeing how much happier his subjects were, realized the error of his ways and repealed the joke tax."
        </Typography>
    }
}
