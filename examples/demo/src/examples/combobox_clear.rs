use gpui::{Context, IntoElement, Render, SharedString, Window};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const FRAMEWORKS: [&str; 5] = ["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"];

pub struct ComboboxClear {
    value: Vec<SharedString>,
}

impl ComboboxClear {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: vec!["Next.js".into()],
        }
    }
}

impl Render for ComboboxClear {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Combobox
                input=<ComboboxInput placeholder="Select a framework" show_clear=true />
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
