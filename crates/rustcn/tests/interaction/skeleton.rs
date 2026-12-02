//! Window tests of `Skeleton`.

use gpui::{TestAppContext, prelude::*, px, size};
use rustcn::Skeleton;

use crate::support::measure;

#[gpui::test]
fn skeleton_takes_the_size_it_is_given(cx: &mut TestAppContext) {
    let bar = measure(cx, || Skeleton::new().h_4().w(px(150.)).into_any_element());
    let circle = measure(cx, || Skeleton::new().size_10().into_any_element());
    assert_eq!(bar, size(px(150.), px(16.)));
    assert_eq!(circle, size(px(40.), px(40.)));
}
