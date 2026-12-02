use gpui::{Context, Entity, IntoElement, Render, SharedString, Window, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const ITEMS: [(&str, &str); 4] = [
    ("top", "Top"),
    ("bottom", "Bottom"),
    ("left", "Left"),
    ("right", "Right"),
];

pub struct ToggleGroupSizes {
    small: Vec<SharedString>,
    default: Vec<SharedString>,
}

impl ToggleGroupSizes {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            small: vec!["top".into()],
            default: vec!["top".into()],
        }
    }
}

impl Render for ToggleGroupSizes {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <div flex flex_col gap_4>
                {group(&entity, ToggleSize::Small, self.small.clone(), |this| &mut this.small)}
                {group(&entity, ToggleSize::Default, self.default.clone(), |this| &mut this.default)}
            </div>
        }
    }
}

fn group(
    entity: &Entity<ToggleGroupSizes>,
    size: ToggleSize,
    value: Vec<SharedString>,
    field: fn(&mut ToggleGroupSizes) -> &mut Vec<SharedString>,
) -> ToggleGroup {
    let entity = entity.clone();
    markup! {
        <ToggleGroup
            id={("size", size as usize)}
            size={size}
            variant={ToggleVariant::Outline}
            value={value}
            on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                *field(this) = value;
                cx.notify();
            })}
        >
            for (value, label) in ITEMS {
                <ToggleGroupItem value={value}>{label}</ToggleGroupItem>
            }
        </ToggleGroup>
    }
}
