//! Window tests of `Icon`.

use gpui::{TestAppContext, prelude::*, px, size};
use rustcn::{Icon, IconName};

use crate::support::measure;

#[gpui::test]
fn icon_is_16px_unless_sized(cx: &mut TestAppContext) {
    let default = measure(cx, || Icon::new(IconName::Info).into_any_element());
    let sized = measure(cx, || Icon::new(IconName::Info).size_6().into_any_element());
    assert_eq!(default, size(px(16.), px(16.)));
    assert_eq!(sized, size(px(24.), px(24.)));
}
