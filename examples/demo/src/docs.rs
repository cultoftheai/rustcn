//! The documentation window: header, sidebar, the open page and its table of contents.

use std::collections::HashMap;

use gpui::{
    AnyView, App, ClipboardItem, Context, FocusHandle, Focusable, IntoElement, Render,
    ScrollHandle, Window, div, point, prelude::*, px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use crate::model::{Page, Preview};
use crate::{ToggleTheme, pages};

/// Window width below which the "On This Page" column is hidden.
const TOC_MIN_WINDOW_WIDTH: f32 = 1280.;

/// The documentation window's root view.
pub struct Docs {
    focus_handle: FocusHandle,
    pub(crate) pages: Vec<Page>,
    pub(crate) current: usize,
    pub(crate) scroll: ScrollHandle,
    pub(crate) sidebar_scroll: ScrollHandle,
    /// The page whose sidebar item is scrolled into view once the sidebar is laid out.
    pub(crate) pending_sidebar_reveal: Option<usize>,
    /// The heading last scrolled to with [`Docs::scroll_to_block`], active in "On This Page"
    /// until the page is scrolled by hand.
    pub(crate) selected_heading: Option<usize>,
    pub(crate) views: HashMap<&'static str, AnyView>,
    pub(crate) expanded: HashMap<&'static str, ScrollHandle>,
}

impl Docs {
    /// Creates the view showing the first page.
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            pages: pages::all(),
            current: 0,
            scroll: ScrollHandle::new(),
            sidebar_scroll: ScrollHandle::new(),
            pending_sidebar_reveal: None,
            selected_heading: None,
            views: HashMap::new(),
            expanded: HashMap::new(),
        }
    }

    /// The page being shown.
    pub fn page(&self) -> &Page {
        &self.pages[self.current]
    }

    /// Shows the page at `ix`, scrolled to the top, and scrolls the sidebar to its item.
    pub fn open(&mut self, ix: usize, cx: &mut Context<Self>) {
        self.current = ix;
        self.selected_heading = None;
        self.scroll.set_offset(point(px(0.), px(0.)));
        self.pending_sidebar_reveal = Some(ix);
        cx.notify();
    }

    /// Scrolls the page so that its heading block at `ix` is at the top, and makes it the
    /// active heading.
    pub(crate) fn scroll_to_block(&mut self, ix: usize, cx: &mut Context<Self>) {
        self.scroll.scroll_to_top_of_item(ix + 1);
        self.selected_heading = Some(ix);
        cx.notify();
    }

    /// Lets the scroll position choose the active heading again, after the page is scrolled.
    pub(crate) fn forget_selected_heading(&mut self, cx: &mut Context<Self>) {
        if self.selected_heading.take().is_some() {
            cx.notify();
        }
    }

    /// Shows the whole source of an example instead of its first lines.
    pub(crate) fn expand(&mut self, name: &'static str, cx: &mut Context<Self>) {
        self.expanded.entry(name).or_default();
        cx.notify();
    }

    /// Copies `text` to the system clipboard.
    pub(crate) fn copy(text: &str, cx: &mut App) {
        cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
    }

    /// Creates the views of the current page's stateful examples that do not exist yet.
    fn create_example_views(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let missing: Vec<_> = self
            .page()
            .examples()
            .filter(|example| !self.views.contains_key(example.name))
            .filter_map(|example| match example.preview {
                Preview::View(build) => Some((example.name, build)),
                Preview::Element(_) => None,
            })
            .collect();
        for (name, build) in missing {
            let view = build(window, cx);
            self.views.insert(name, view);
        }
    }

    fn toggle_theme(&mut self, _: &ToggleTheme, _: &mut Window, cx: &mut Context<Self>) {
        Theme::toggle(cx);
    }
}

impl Focusable for Docs {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for Docs {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.create_example_views(window, cx);
        self.reveal_pending_sidebar_item(window, cx);
        let theme = cx.theme();
        let show_toc = window.viewport_size().width >= px(TOC_MIN_WINDOW_WIDTH);
        markup! {
            <div
                id="docs"
                key_context="Docs"
                track_focus={&self.focus_handle}
                on_action={cx.listener(Self::toggle_theme)}
                size_full
                flex
                flex_col
                bg={theme.background}
                text_color={theme.foreground}
                font_family={theme.font_sans.clone()}
            >
                {self.render_header(cx)}
                <div flex flex_1 min_h_0>
                    {self.render_sidebar(cx)}
                    {self.render_content(window, cx)}
                    if show_toc {
                        {self.render_toc(cx)}
                    }
                </div>
                <Toaster />
            </div>
        }
    }
}
