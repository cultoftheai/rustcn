use gpui::{Context, IntoElement, Render, SharedString, Window};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const FRAMEWORKS: [&str; 5] = ["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"];

pub struct ComboboxAutoHighlight {
    value: Vec<SharedString>,
}

impl ComboboxAutoHighlight {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { value: Vec::new() }
    }
}

impl Render for ComboboxAutoHighlight {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Combobox
                auto_highlight=true
                input=<ComboboxInput placeholder="Select a framework" />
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
