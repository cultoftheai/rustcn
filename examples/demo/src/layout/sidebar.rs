//! The left column: the page list, grouped like the sidebar of the shadcn docs.

use gpui::{
    Context, Div, FontWeight, SharedString, Stateful, div, prelude::*, px, transparent_black,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use crate::docs::Docs;
use crate::model::Group;

const SIDEBAR_WIDTH: f32 = 288.;
const ITEM_GROUP: &str = "sidebar-item";

const GROUPS: [(Group, &str); 3] = [
    (Group::Sections, "Sections"),
    (Group::Components, "Components"),
    (Group::AiElements, "AI Elements"),
];

impl Docs {
    pub(crate) fn render_sidebar(&self, cx: &Context<Self>) -> Stateful<Div> {
        markup! {
            <div
                id="sidebar"
                flex
                flex_col
                flex_none
                w={px(SIDEBAR_WIDTH)}
                h_full
                overflow_y_scroll
                border_r_1
                border_color={cx.theme().border}
                pl_2p5
                pt_8
                pb_8
            >
                for (group, label) in GROUPS {
                    {self.render_sidebar_group(group, label, cx)}
                }
            </div>
        }
    }

    fn render_sidebar_group(&self, group: Group, label: &'static str, cx: &Context<Self>) -> Div {
        let pages = self
            .pages
            .iter()
            .enumerate()
            .filter(move |(_, page)| page.group == group);
        markup! {
            <div flex flex_col p_2>
                <div
                    flex
                    items_center
                    h_8
                    px_2
                    text_xs
                    font_weight={FontWeight::MEDIUM}
                    text_color={cx.theme().muted_foreground}
                >
                    {label}
                </div>
                <div flex flex_col gap_0p5>
                    for (ix, page) in pages {
                        {self.render_sidebar_item(ix, page.title.clone(), cx)}
                    }
                </div>
            </div>
        }
    }

    fn render_sidebar_item(
        &self,
        ix: usize,
        title: SharedString,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let theme = cx.theme();
        let hover_background = theme.accent;
        let (background, border) = if ix == self.current {
            (theme.accent, theme.accent)
        } else {
            (transparent_black(), transparent_black())
        };
        markup! {
            <div
                id={("sidebar-item", ix)}
                group={ITEM_GROUP}
                flex
                items_center
                w_full
                cursor_pointer
                on_click={cx.listener(move |this, _, _, cx| this.open(ix, cx))}
            >
                <div
                    flex
                    items_center
                    h={px(30.)}
                    px_2
                    rounded={theme.radius_md}
                    border_1
                    border_color={border}
                    bg={background}
                    text_size={px(12.8)}
                    font_weight={FontWeight::MEDIUM}
                    group_hover={ITEM_GROUP, move |style| style.bg(hover_background)}
                >
                    {title}
                </div>
            </div>
        }
    }
}
