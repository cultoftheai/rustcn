//! shadcn `dashboard-01`: an inset sidebar, a site header, four section cards, an interactive
//! area chart and, below it, the documents data table.

mod app_sidebar;
mod chart_area_interactive;
mod layout;
mod section_cards;

use gpui::{AnyElement, App, Context, FontWeight, IntoElement, Pixels, Render, SharedString, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use layout::Layout;

/// The width of the sidebar (`--sidebar-width: calc(var(--spacing) * 72)`).
const SIDEBAR_WIDTH: Pixels = px(288.);

/// The height of the site header (`--header-height: calc(var(--spacing) * 12)`).
const HEADER_HEIGHT: Pixels = px(48.);

/// The dashboard-01 block.
pub struct Dashboard01 {
    sidebar_open: bool,
    document_menu: Option<usize>,
    user_menu_open: bool,
    time_range: SharedString,
}

impl Dashboard01 {
    /// Creates the block with the sidebar open. A window narrower than 768px starts on the
    /// last 7 days of the chart, like `useIsMobile`.
    pub fn new(window: &mut Window, _: &mut Context<Self>) -> Self {
        let mobile = window.viewport_size().width < px(768.);
        Self {
            sidebar_open: true,
            document_menu: None,
            user_menu_open: false,
            time_range: if mobile { "7d" } else { "90d" }.into(),
        }
    }

    /// The page under the header: the section cards, the chart and the documents table.
    fn page_body(&self, layout: Layout, cx: &Context<Self>) -> impl IntoElement {
        let spacing = if layout.medium() { px(24.) } else { px(16.) };
        markup! {
            <div flex_none flex flex_col gap={spacing} py={spacing}>
                {section_cards::section_cards(layout, cx)}
                <div px={layout.padding()}>
                    {chart_area_interactive::chart_area_interactive(self, layout, cx)}
                </div>
                {..self.documents_table()}
            </div>
        }
    }

    /// The slot of the documents data table (`<DataTable data={data} />`), below the chart. The
    /// `DataTable` view of its own module goes here; until it exists the slot is empty.
    fn documents_table(&self) -> Option<AnyElement> {
        None
    }
}

impl Render for Dashboard01 {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let layout = Layout::new(window.viewport_size().width, self.sidebar_open);
        markup! {
            <SidebarProvider
                size_full
                open={self.sidebar_open}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.sidebar_open = open;
                    cx.notify();
                })}
                sidebar={app_sidebar::app_sidebar(self, cx)}
            >
                <SidebarInset>
                    {site_header(layout, cx)}
                    <ScrollArea flex_1 min_h_0>
                        {self.page_body(layout, cx)}
                    </ScrollArea>
                </SidebarInset>
            </SidebarProvider>
        }
    }
}

/// The header of the inset: the sidebar trigger, a vertical separator and the page title.
fn site_header(layout: Layout, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    let (gap, padding) = if layout.large() {
        (px(8.), px(24.))
    } else {
        (px(4.), px(16.))
    };
    markup! {
        <div flex flex_none items_center gap_2 h={HEADER_HEIGHT} border_b_1 border_color={theme.border}>
            <div flex w_full items_center gap={gap} px={padding}>
                <SidebarTrigger ml={px(-4.)} />
                <Separator orientation={SeparatorOrientation::Vertical} mx_2 h_4 />
                <div text_size={theme.text_base} font_weight={FontWeight::MEDIUM}>"Documents"</div>
            </div>
        </div>
    }
}
