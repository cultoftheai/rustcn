//! Window tests of `Spinner`.

use gpui::{TestAppContext, prelude::*, px, size};
use rustcn::Spinner;

use crate::support::measure;

#[gpui::test]
fn spinner_is_16px_unless_sized(cx: &mut TestAppContext) {
    let default = measure(cx, || Spinner::new().into_any_element());
    let sized = measure(cx, || Spinner::new().size_8().into_any_element());
    assert_eq!(default, size(px(16.), px(16.)));
    assert_eq!(sized, size(px(32.), px(32.)));
}
