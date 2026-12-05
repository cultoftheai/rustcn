//! The left column: the page list, grouped like the sidebar of the shadcn docs.

use gpui::{
    Context, Div, FontWeight, Pixels, SharedString, Stateful, Window, div, prelude::*, px,
    transparent_black,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use crate::docs::Docs;
use crate::model::Group;

const SIDEBAR_WIDTH: f32 = 288.;
const ITEM_GROUP: &str = "sidebar-item";
/// The padding around each group of the shadcn sidebar.
const GROUP_PADDING: f32 = 8.;

const GROUPS: [(Group, &str); 3] = [
    (Group::Sections, "Sections"),
    (Group::Components, "Components"),
    (Group::AiElements, "AI Elements"),
];

impl Docs {
    /// The scrolling page list. The group labels and the items are all its direct children,
    /// so that its scroll handle can scroll to an item.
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
                track_scroll={&self.sidebar_scroll}
                border_r_1
                border_color={cx.theme().border}
                pl_2p5
                pt_8
                pb={px(32. + GROUP_PADDING)}
            >
                for (position, (group, label)) in GROUPS.into_iter().enumerate() {
                    {group_label(label, position == 0, cx)}
                    for (row, ix) in self.group_pages(group).enumerate() {
                        {self.render_sidebar_item(ix, self.pages[ix].title.clone(), row == 0, cx)}
                    }
                }
            </div>
        }
    }

    /// Scrolls the sidebar to the item of the page waiting to be revealed. Before the first
    /// layout the sidebar has no item bounds to scroll to, so it retries after the frame is drawn.
    pub(crate) fn reveal_pending_sidebar_item(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(ix) = self.pending_sidebar_reveal else {
            return;
        };
        if self.sidebar_scroll.bounds_for_item(0).is_none() {
            cx.defer_in(window, |_, _, cx| cx.notify());
            return;
        }
        self.pending_sidebar_reveal = None;
        self.reveal_sidebar_item(ix);
    }

    /// Scrolls the sidebar the least needed to show the item of the page at `ix`.
    fn reveal_sidebar_item(&self, ix: usize) {
        if let Some(row) = self.sidebar_row(ix) {
            self.sidebar_scroll.scroll_to_item(row);
        }
    }

    /// The position of the item of the page at `ix` among the children of the sidebar.
    pub(crate) fn sidebar_row(&self, ix: usize) -> Option<usize> {
        let mut rows = GROUPS
            .iter()
            .flat_map(|(group, _)| std::iter::once(None).chain(self.group_pages(*group).map(Some)));
        rows.position(|page| page == Some(ix))
    }

    /// The indexes of the pages in `group`, in sidebar order.
    fn group_pages(&self, group: Group) -> impl Iterator<Item = usize> + '_ {
        self.pages
            .iter()
            .enumerate()
            .filter(move |(_, page)| page.group == group)
            .map(|(ix, _)| ix)
    }

    fn render_sidebar_item(
        &self,
        ix: usize,
        title: SharedString,
        first: bool,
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
                flex_none
                items_center
                mx={px(GROUP_PADDING)}
                mt={if first { px(0.) } else { px(2.) }}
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

/// The label above the items of a group, with the space of the group paddings above it.
fn group_label(label: &'static str, first: bool, cx: &Context<Docs>) -> Div {
    markup! {
        <div
            flex
            flex_none
            items_center
            h_8
            mx={px(GROUP_PADDING)}
            mt={label_spacing(first)}
            px_2
            text_xs
            font_weight={FontWeight::MEDIUM}
            text_color={cx.theme().muted_foreground}
        >
            {label}
        </div>
    }
}

/// The top padding of the first group, or the bottom and top paddings between two groups.
fn label_spacing(first: bool) -> Pixels {
    if first {
        px(GROUP_PADDING)
    } else {
        px(2. * GROUP_PADDING)
    }
}
