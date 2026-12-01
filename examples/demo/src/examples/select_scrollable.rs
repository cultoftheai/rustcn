use gpui::{Context, IntoElement, Render, SharedString, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const TIMEZONES: [(&str, &[(&str, &str)]); 5] = [
    (
        "North America",
        &[
            ("est", "Eastern Standard Time"),
            ("cst", "Central Standard Time"),
            ("mst", "Mountain Standard Time"),
            ("pst", "Pacific Standard Time"),
            ("akst", "Alaska Standard Time"),
            ("hst", "Hawaii Standard Time"),
        ],
    ),
    (
        "Europe & Africa",
        &[
            ("gmt", "Greenwich Mean Time"),
            ("cet", "Central European Time"),
            ("eet", "Eastern European Time"),
            ("west", "Western European Summer Time"),
            ("cat", "Central Africa Time"),
            ("eat", "East Africa Time"),
        ],
    ),
    (
        "Asia",
        &[
            ("msk", "Moscow Time"),
            ("ist", "India Standard Time"),
            ("cst_china", "China Standard Time"),
            ("jst", "Japan Standard Time"),
            ("kst", "Korea Standard Time"),
            ("ist_indonesia", "Indonesia Central Standard Time"),
        ],
    ),
    (
        "Australia & Pacific",
        &[
            ("awst", "Australian Western Standard Time"),
            ("acst", "Australian Central Standard Time"),
            ("aest", "Australian Eastern Standard Time"),
            ("nzst", "New Zealand Standard Time"),
            ("fjt", "Fiji Time"),
        ],
    ),
    (
        "South America",
        &[
            ("art", "Argentina Time"),
            ("bot", "Bolivia Time"),
            ("brt", "Brasilia Time"),
            ("clt", "Chile Standard Time"),
        ],
    ),
];

pub struct SelectScrollable {
    value: Option<SharedString>,
}

impl SelectScrollable {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { value: None }
    }
}

impl Render for SelectScrollable {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Select
                value={self.value.clone()}
                on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                    this.value = value;
                    cx.notify();
                })}
                trigger=<SelectTrigger w_full max_w={px(256.)} placeholder="Select a timezone" />
            >
                <SelectContent>
                    for (region, zones) in TIMEZONES {
                        <SelectGroup>
                            <SelectLabel>{region}</SelectLabel>
                            for (value, label) in zones.iter().copied() {
                                <SelectItem value={value}>{label}</SelectItem>
                            }
                        </SelectGroup>
                    }
                </SelectContent>
            </Select>
        }
    }
}
