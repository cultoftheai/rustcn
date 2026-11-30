use gpui::{IntoElement, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn button_with_icon() -> impl IntoElement {
    markup! {
        <div flex gap_2>
            <Button variant={ButtonVariant::Outline} icon_start={IconName::GitBranch}>
                "New Branch"
            </Button>
            <Button variant={ButtonVariant::Outline} icon_end={IconName::GitFork}>
                "Fork"
            </Button>
        </div>
    }
}
