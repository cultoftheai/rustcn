//! Window tests of `Item`.

use gpui::{Pixels, TestAppContext, div, prelude::*, px};
use rustcn::{
    Item, ItemContent, ItemDescription, ItemFooter, ItemGroup, ItemHeader, ItemMedia,
    ItemMediaVariant, ItemSeparator, ItemSize, ItemTitle,
};

use crate::support::{Log, click, measure, open_window, target};

fn assert_close(actual: Pixels, expected: Pixels) {
    assert!(
        (actual - expected).abs() <= px(1.),
        "{actual:?} is not within 1px of {expected:?}"
    );
}

fn long_text() -> String {
    "word ".repeat(40)
}

fn media_item(size: ItemSize) -> Item {
    Item::new()
        .size(size)
        .child(ItemMedia::new().child(div().w(px(20.)).h(px(20.))))
}

#[gpui::test]
fn clicking_item_calls_handler(cx: &mut TestAppContext) {
    let clicks: Log<()> = Log::default();
    let log = clicks.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "item",
            Item::new()
                .size_full()
                .on_click(move |_, _, _| log.borrow_mut().push(())),
        )
        .into_any_element()
    });
    click(cx, "item");
    assert_eq!(clicks.borrow().len(), 1);
}

#[gpui::test]
fn image_media_follows_item_size(cx: &mut TestAppContext) {
    let cases = [
        (ItemSize::Default, px(62.)),
        (ItemSize::Small, px(54.)),
        (ItemSize::ExtraSmall, px(42.)),
    ];
    for (size, height) in cases {
        let measured = measure(cx, move || {
            Item::new()
                .size(size)
                .child(ItemMedia::new().variant(ItemMediaVariant::Image))
                .into_any_element()
        });
        assert_eq!(measured.height, height, "{size:?}");
    }
}

#[gpui::test]
fn title_clamps_to_one_line(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        Item::new()
            .w(px(200.))
            .child(ItemContent::new().child(ItemTitle::new().child(long_text())))
            .into_any_element()
    });
    assert_close(measured.height, px(41.25));
}

#[gpui::test]
fn description_clamps_to_two_lines(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        Item::new()
            .w(px(200.))
            .child(ItemContent::new().child(ItemDescription::new().child(long_text())))
            .into_any_element()
    });
    assert_close(measured.height, px(64.));
}

#[gpui::test]
fn header_and_footer_take_their_own_rows(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        Item::new()
            .child(ItemHeader::new().child(div().h(px(20.))))
            .child(ItemContent::new().child(ItemTitle::new().child("Title")))
            .child(ItemFooter::new().child(div().h(px(20.))))
            .into_any_element()
    });
    assert_close(measured.height, px(101.25));
}

#[gpui::test]
fn group_gap_follows_item_size(cx: &mut TestAppContext) {
    let cases = [
        (ItemSize::Default, px(100.)),
        (ItemSize::Small, px(94.)),
        (ItemSize::ExtraSmall, px(84.)),
    ];
    for (size, height) in cases {
        let measured = measure(cx, move || {
            ItemGroup::new()
                .child(media_item(size))
                .child(media_item(size))
                .into_any_element()
        });
        assert_eq!(measured.height, height, "{size:?}");
    }
}

#[gpui::test]
fn separator_adds_its_margin_between_items(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        ItemGroup::new()
            .child(media_item(ItemSize::Default))
            .child(ItemSeparator::new())
            .child(media_item(ItemSize::Default))
            .into_any_element()
    });
    assert_eq!(measured.height, px(133.));
}
