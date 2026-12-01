//! Window tests of `Avatar` and `AvatarGroup`.

use gpui::{TestAppContext, prelude::*, px, size};
use rustcn::{Avatar, AvatarGroup, AvatarGroupCount, AvatarSize};

use crate::support::measure;

#[gpui::test]
fn default_avatar_is_a_32px_square(cx: &mut TestAppContext) {
    let measured = measure(cx, || Avatar::new().fallback("CN").into_any_element());
    assert_eq!(measured, size(px(32.), px(32.)));
}

#[gpui::test]
fn small_avatar_is_a_24px_square(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        Avatar::new()
            .size(AvatarSize::Small)
            .fallback("CN")
            .into_any_element()
    });
    assert_eq!(measured, size(px(24.), px(24.)));
}

#[gpui::test]
fn large_avatar_is_a_40px_square(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        Avatar::new()
            .size(AvatarSize::Large)
            .fallback("CN")
            .into_any_element()
    });
    assert_eq!(measured, size(px(40.), px(40.)));
}

#[gpui::test]
fn avatar_with_missing_image_is_a_32px_square(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        Avatar::new()
            .image("images/missing.png")
            .fallback("CN")
            .into_any_element()
    });
    assert_eq!(measured, size(px(32.), px(32.)));
}

#[gpui::test]
fn avatar_group_overlaps_avatars_by_8px(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        AvatarGroup::new()
            .children([
                Avatar::new().fallback("CN"),
                Avatar::new().fallback("LR"),
                Avatar::new().fallback("ER"),
            ])
            .into_any_element()
    });
    assert_eq!(measured, size(px(80.), px(32.)));
}

#[gpui::test]
fn group_count_joins_the_overlapping_row(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        AvatarGroup::new()
            .children([
                Avatar::new().fallback("CN"),
                Avatar::new().fallback("LR"),
                Avatar::new().fallback("ER"),
            ])
            .count(AvatarGroupCount::new().child("+3"))
            .into_any_element()
    });
    assert_eq!(measured, size(px(104.), px(32.)));
}

#[gpui::test]
fn group_count_of_large_avatars_is_40px(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        AvatarGroup::new()
            .children([
                Avatar::new().size(AvatarSize::Large).fallback("CN"),
                Avatar::new().size(AvatarSize::Large).fallback("LR"),
            ])
            .count(AvatarGroupCount::new().child("+3"))
            .into_any_element()
    });
    assert_eq!(measured, size(px(104.), px(40.)));
}

#[gpui::test]
fn avatar_group_keeps_its_width_in_a_flex_row(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        gpui::div()
            .flex()
            .child(
                AvatarGroup::new()
                    .child(Avatar::new())
                    .child(Avatar::new())
                    .child(Avatar::new()),
            )
            .into_any_element()
    });
    assert_eq!(measured, size(px(80.), px(32.)));
}
