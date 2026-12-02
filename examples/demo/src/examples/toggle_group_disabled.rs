use gpui::IntoElement;
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn toggle_group_disabled() -> impl IntoElement {
    markup! {
        <ToggleGroup disabled=true>
            <ToggleGroupItem value="bold" icon={IconName::Bold} />
            <ToggleGroupItem value="italic" icon={IconName::Italic} />
            <ToggleGroupItem value="strikethrough" icon={IconName::Underline} />
        </ToggleGroup>
    }
}
