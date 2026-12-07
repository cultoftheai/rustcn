//! Window tests of `Field`.

use gpui::{TestAppContext, div, prelude::*, px};
use rustcn::{
    Field, FieldContent, FieldDescription, FieldError, FieldGroup, FieldLabel, FieldLegend,
    FieldLegendVariant, FieldOrientation, FieldSeparator, FieldSet, FieldTitle, RadioGroup,
    RadioGroupItem,
};

use crate::support::{Log, click, measure, open_window, target};

#[gpui::test]
fn vertical_field_stacks_children_8px_apart(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Field::new()
            .w(px(200.))
            .child(div().h(px(20.)))
            .child(div().h(px(20.)))
            .into_any_element()
    });
    assert_eq!(size.height, px(48.));
}

#[gpui::test]
fn horizontal_field_places_children_in_a_row(cx: &mut TestAppContext) {
    let row = measure(cx, || {
        Field::new()
            .w(px(200.))
            .orientation(FieldOrientation::Horizontal)
            .child(div().w(px(20.)).h(px(20.)))
            .child(div().w(px(20.)).h(px(30.)))
            .into_any_element()
    });
    assert_eq!(row.height, px(30.));
    let column = measure(cx, || {
        Field::new()
            .w(px(200.))
            .child(div().w(px(20.)).h(px(20.)))
            .child(div().w(px(20.)).h(px(30.)))
            .into_any_element()
    });
    assert_eq!(column.height, px(58.));
}

#[gpui::test]
fn description_before_control_sits_4px_closer(cx: &mut TestAppContext) {
    let second_to_last = measure(cx, || {
        Field::new()
            .w(px(200.))
            .child(div().h(px(20.)))
            .child(FieldDescription::new().child("Help"))
            .child(div().h(px(20.)))
            .into_any_element()
    });
    assert_eq!(second_to_last.height, px(73.));
    let last = measure(cx, || {
        Field::new()
            .w(px(200.))
            .child(div().h(px(20.)))
            .child(div().h(px(20.)))
            .child(FieldDescription::new().child("Help"))
            .into_any_element()
    });
    assert_eq!(last.height, px(77.));
}

#[gpui::test]
fn fieldset_puts_legend_6px_above_content(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        FieldSet::new()
            .w(px(200.))
            .child(FieldLegend::new().child("Profile"))
            .child(div().h(px(20.)))
            .child(div().h(px(20.)))
            .into_any_element()
    });
    assert_eq!(size.height, px(86.));
}

#[gpui::test]
fn fieldset_with_radio_group_uses_12px_gap(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        FieldSet::new()
            .w(px(200.))
            .child(div().h(px(20.)))
            .child(
                RadioGroup::new().child(RadioGroupItem::new().value("a").child(div().h(px(20.)))),
            )
            .into_any_element()
    });
    assert_eq!(size.height, px(52.));
}

#[gpui::test]
fn legend_variants_set_text_line(cx: &mut TestAppContext) {
    let legend = measure(cx, || {
        FieldLegend::new().child("Profile").into_any_element()
    });
    assert_eq!(legend.height, px(24. + 6.));
    let label = measure(cx, || {
        FieldLegend::new()
            .variant(FieldLegendVariant::Label)
            .child("Profile")
            .into_any_element()
    });
    assert_eq!(label.height, px(20. + 6.));
}

#[gpui::test]
fn field_group_stacks_children_20px_apart(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        FieldGroup::new()
            .w(px(200.))
            .child(div().h(px(20.)))
            .child(div().h(px(20.)))
            .into_any_element()
    });
    assert_eq!(size.height, px(60.));
}

#[gpui::test]
fn field_separator_overlaps_the_gaps(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        FieldGroup::new()
            .w(px(200.))
            .child(div().h(px(20.)))
            .child(FieldSeparator::new())
            .child(div().h(px(20.)))
            .into_any_element()
    });
    assert_eq!(size.height, px(84.));
}

#[gpui::test]
fn field_content_stacks_children_2px_apart(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        FieldContent::new()
            .w(px(200.))
            .child(div().h(px(20.)))
            .child(div().h(px(20.)))
            .into_any_element()
    });
    assert_eq!(size.height, px(42.));
}

#[gpui::test]
fn field_label_click_calls_handler(cx: &mut TestAppContext) {
    let clicks: Log<()> = Log::default();
    let log = clicks.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "label",
            FieldLabel::new()
                .id("label")
                .size_full()
                .on_click(move |_, _, _| log.borrow_mut().push(()))
                .child("Go"),
        )
        .into_any_element()
    });
    click(cx, "label");
    assert_eq!(clicks.borrow().len(), 1);
}

#[gpui::test]
fn field_label_line_is_19_25px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        FieldLabel::new().child("Username").into_any_element()
    });
    assert_eq!(size.height, px(19.5));
}

#[gpui::test]
fn field_label_around_field_is_a_padded_card(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        FieldLabel::new()
            .w(px(200.))
            .child(Field::new().child(div().h(px(20.))))
            .into_any_element()
    });
    assert_eq!(size.height, px(42.));
}

#[gpui::test]
fn field_label_keeps_its_text_with_a_user_font_weight(cx: &mut TestAppContext) {
    let plain = measure(cx, || {
        FieldLabel::new().child("Hard disks").into_any_element()
    });
    let normal = measure(cx, || {
        FieldLabel::new()
            .font_weight(gpui::FontWeight::NORMAL)
            .child("Hard disks")
            .into_any_element()
    });
    assert_eq!(normal.height, plain.height);
}

#[gpui::test]
fn field_title_line_is_19_25px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        FieldTitle::new().child("Price Range").into_any_element()
    });
    assert_eq!(size.height, px(19.5));
}

#[gpui::test]
fn description_line_is_21px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        FieldDescription::new().child("Help").into_any_element()
    });
    assert_eq!(size.height, px(21.));
}

#[gpui::test]
fn description_keeps_its_line_when_centered(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        FieldDescription::new()
            .text_center()
            .child("Help")
            .into_any_element()
    });
    assert_eq!(size.height, px(21.));
}

#[gpui::test]
fn error_line_is_20px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        FieldError::new()
            .child("Choose another.")
            .into_any_element()
    });
    assert_eq!(size.height, px(20.));
}
