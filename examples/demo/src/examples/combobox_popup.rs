use gpui::{Context, IntoElement, Render, SharedString, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const COUNTRIES: [(&str, &str, &str, &str); 20] = [
    ("", "", "Select country", ""),
    ("ar", "argentina", "Argentina", "South America"),
    ("au", "australia", "Australia", "Oceania"),
    ("br", "brazil", "Brazil", "South America"),
    ("ca", "canada", "Canada", "North America"),
    ("cn", "china", "China", "Asia"),
    ("co", "colombia", "Colombia", "South America"),
    ("eg", "egypt", "Egypt", "Africa"),
    ("fr", "france", "France", "Europe"),
    ("de", "germany", "Germany", "Europe"),
    ("it", "italy", "Italy", "Europe"),
    ("jp", "japan", "Japan", "Asia"),
    ("ke", "kenya", "Kenya", "Africa"),
    ("mx", "mexico", "Mexico", "North America"),
    ("nz", "new-zealand", "New Zealand", "Oceania"),
    ("ng", "nigeria", "Nigeria", "Africa"),
    ("za", "south-africa", "South Africa", "Africa"),
    ("kr", "south-korea", "South Korea", "Asia"),
    ("gb", "united-kingdom", "United Kingdom", "Europe"),
    ("us", "united-states", "United States", "North America"),
];

pub struct ComboboxPopup {
    value: Vec<SharedString>,
}

impl ComboboxPopup {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: vec!["".into()],
        }
    }
}

impl Render for ComboboxPopup {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Combobox
                trigger=<ComboboxTrigger w={px(256.)} />
                value={self.value.clone()}
                on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                    this.value = value;
                    cx.notify();
                })}
            >
                <ComboboxContent empty="No items found." input=<ComboboxInput show_trigger=false placeholder="Search" />>
                    for (_, value, label, _) in COUNTRIES {
                        <ComboboxItem value={value}>{label}</ComboboxItem>
                    }
                </ComboboxContent>
            </Combobox>
        }
    }
}
