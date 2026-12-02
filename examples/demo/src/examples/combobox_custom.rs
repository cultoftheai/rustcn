use gpui::{Context, IntoElement, Render, SharedString, Window, prelude::*};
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

pub struct ComboboxCustom {
    value: Vec<SharedString>,
}

impl ComboboxCustom {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { value: Vec::new() }
    }
}

impl Render for ComboboxCustom {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Combobox
                input=<ComboboxInput placeholder="Search countries..." />
                value={self.value.clone()}
                on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                    this.value = value;
                    cx.notify();
                })}
            >
                <ComboboxContent empty="No countries found.">
                    for (ix, (code, value, label, continent)) in COUNTRIES.into_iter().skip(1).enumerate() {
                        <ComboboxItem
                            value={value}
                            content=<Item id={("country", ix)} size={ItemSize::ExtraSmall} p_0>
                                <ItemContent>
                                    <ItemTitle whitespace_nowrap>{label}</ItemTitle>
                                    <ItemDescription>{format!("{continent} ({code})")}</ItemDescription>
                                </ItemContent>
                            </Item>
                        >
                            {label}
                        </ComboboxItem>
                    }
                </ComboboxContent>
            </Combobox>
        }
    }
}
