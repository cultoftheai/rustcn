use gpui::{Context, IntoElement, Render, SharedString, Window};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const TIMEZONES: [(&str, [&str; 6]); 3] = [
    (
        "Americas",
        [
            "(GMT-5) New York",
            "(GMT-8) Los Angeles",
            "(GMT-6) Chicago",
            "(GMT-5) Toronto",
            "(GMT-8) Vancouver",
            "(GMT-3) São Paulo",
        ],
    ),
    (
        "Europe",
        [
            "(GMT+0) London",
            "(GMT+1) Paris",
            "(GMT+1) Berlin",
            "(GMT+1) Rome",
            "(GMT+1) Madrid",
            "(GMT+1) Amsterdam",
        ],
    ),
    (
        "Asia/Pacific",
        [
            "(GMT+9) Tokyo",
            "(GMT+8) Shanghai",
            "(GMT+8) Singapore",
            "(GMT+4) Dubai",
            "(GMT+11) Sydney",
            "(GMT+9) Seoul",
        ],
    ),
];

pub struct ComboboxGroups {
    value: Vec<SharedString>,
}

impl ComboboxGroups {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { value: Vec::new() }
    }
}

impl Render for ComboboxGroups {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Combobox
                input=<ComboboxInput placeholder="Select a timezone" />
                value={self.value.clone()}
                on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                    this.value = value;
                    cx.notify();
                })}
            >
                <ComboboxContent empty="No timezones found.">
                    for (ix, (label, items)) in TIMEZONES.iter().enumerate() {
                        <ComboboxGroup>
                            <ComboboxLabel>{*label}</ComboboxLabel>
                            for item in items {
                                <ComboboxItem value={*item}>{*item}</ComboboxItem>
                            }
                            if ix < TIMEZONES.len() - 1 {
                                <ComboboxSeparator />
                            }
                        </ComboboxGroup>
                    }
                </ComboboxContent>
            </Combobox>
        }
    }
}
