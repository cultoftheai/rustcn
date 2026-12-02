use gpui::{Context, IntoElement, Render, SharedString, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const FRAMEWORKS: [&str; 5] = ["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"];

pub struct ComboboxMultiple {
    value: Vec<SharedString>,
}

impl ComboboxMultiple {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: vec!["Next.js".into()],
        }
    }
}

impl Render for ComboboxMultiple {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Combobox
                multiple=true
                auto_highlight=true
                chips=<ComboboxChips w_full max_w={px(320.)} />
                value={self.value.clone()}
                on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                    this.value = value;
                    cx.notify();
                })}
            >
                <ComboboxContent empty="No items found.">
                    for framework in FRAMEWORKS {
                        <ComboboxItem value={framework}>{framework}</ComboboxItem>
                    }
                </ComboboxContent>
            </Combobox>
        }
    }
}
