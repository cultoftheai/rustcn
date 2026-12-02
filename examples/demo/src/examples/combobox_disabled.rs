use gpui::IntoElement;
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const FRAMEWORKS: [&str; 5] = ["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"];

pub fn combobox_disabled() -> impl IntoElement {
    markup! {
        <Combobox input=<ComboboxInput placeholder="Select a framework" disabled=true />>
            <ComboboxContent empty="No items found.">
                for framework in FRAMEWORKS {
                    <ComboboxItem value={framework}>{framework}</ComboboxItem>
                }
            </ComboboxContent>
        </Combobox>
    }
}
