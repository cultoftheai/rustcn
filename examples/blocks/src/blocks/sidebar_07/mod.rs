//! shadcn `sidebar-07`: a sidebar that collapses to icons, beside a header with a breadcrumb
//! and a body of placeholder boxes.

mod data;
mod nav_main;
mod nav_projects;
mod nav_user;
mod team_switcher;

use gpui::{
    AlignSelf, Context, FontWeight, IntoElement, Pixels, Render, Window, div, prelude::*, px, relative,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

/// The window width from which the breadcrumb shows its first item and the boxes sit in three
/// columns (`md:`).
const MD: Pixels = px(768.);

/// The width of the sidebar when it is open and when it shows only its icons.
const SIDEBAR_WIDTH: Pixels = px(256.);
const SIDEBAR_ICON_WIDTH: Pixels = px(48.);

/// The sidebar-07 block.
pub struct Sidebar07 {
    open: bool,
    active_team: usize,
    team_menu_open: bool,
    nav_open: [bool; 4],
    project_menu: Option<usize>,
    user_menu_open: bool,
}

impl Sidebar07 {
    /// Creates the block with the sidebar open and "Playground" expanded.
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            open: true,
            active_team: 0,
            team_menu_open: false,
            nav_open: [true, false, false, false],
            project_menu: None,
            user_menu_open: false,
        }
    }

    /// The header: the trigger, a vertical separator and the breadcrumb, 64px high, 48px when
    /// the sidebar is collapsed to its icons (never below `md:`, where it is a sheet).
    fn header(&self, window: &Window) -> impl IntoElement {
        let wide = window.viewport_size().width >= MD;
        let icons = wide && !self.open;
        markup! {
            <div flex flex_none items_center gap_2 h={if icons { px(48.) } else { px(64.) }}>
                <div flex items_center gap_2 px_4>
                    <SidebarTrigger ml={px(-4.)} />
                    {header_separator()}
                    <Breadcrumb flex_nowrap>
                        if wide {
                            <BreadcrumbItem>
                                <BreadcrumbLink>"Build Your Application"</BreadcrumbLink>
                            </BreadcrumbItem>
                            <BreadcrumbSeparator />
                        }
                        <BreadcrumbItem>
                            <BreadcrumbPage>"Data Fetching"</BreadcrumbPage>
                        </BreadcrumbItem>
                    </Breadcrumb>
                </div>
            </div>
        }
    }

    /// The body: a row of three video-shaped boxes (one column below `md:`) above a box that
    /// fills the rest of the window, or the window height below `md:`.
    fn body(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let viewport = window.viewport_size();
        let columns = if viewport.width >= MD { 3 } else { 1 };
        let box_height = video_height(self.content_width(viewport.width), columns);
        let fill = theme.muted.opacity(0.5);
        markup! {
            <div flex flex_1 flex_col gap_4 p_4 pt_0>
                <div grid grid_cols={columns} gap_4>
                    for _ in 0..3 {
                        <div h={box_height} rounded={theme.radius_xl} bg={fill} />
                    }
                </div>
                <div
                    flex_1
                    min_h={if columns == 1 { viewport.height } else { px(0.) }}
                    rounded={theme.radius_xl}
                    bg={fill}
                />
            </div>
        }
    }

    /// The width of the body content: the window minus the sidebar (none below `md:`, where it
    /// is a sheet) and the 16px padding.
    fn content_width(&self, window_width: Pixels) -> Pixels {
        let sidebar = if window_width < MD {
            px(0.)
        } else if self.open {
            SIDEBAR_WIDTH
        } else {
            SIDEBAR_ICON_WIDTH
        };
        window_width - sidebar - px(32.)
    }
}

impl Render for Sidebar07 {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let expanded = self.open || window.viewport_size().width < MD;
        markup! {
            <SidebarProvider
                size_full
                open={self.open}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.open = open;
                    cx.notify();
                })}
                sidebar=<Sidebar collapsible={SidebarCollapsible::Icon}>
                    <SidebarHeader>{team_switcher::team_switcher(self, cx)}</SidebarHeader>
                    <SidebarContent>
                        {nav_main::nav_main(self, cx)}
                        if expanded {
                            {nav_projects::nav_projects(self, cx)}
                        }
                    </SidebarContent>
                    <SidebarFooter>{nav_user::nav_user(self, cx)}</SidebarFooter>
                    <SidebarRail />
                </Sidebar>
            >
                <SidebarInset>
                    <ScrollArea flex_1 min_h_0>
                        <div flex_none flex flex_col min_h={window.viewport_size().height}>
                            {self.header(window)}
                            {self.body(window, cx)}
                        </div>
                    </ScrollArea>
                </SidebarInset>
            </SidebarProvider>
        }
    }
}

/// The 16px vertical line between the trigger and the breadcrumb, centered in the header
/// (`data-vertical:h-4 data-vertical:self-auto`).
fn header_separator() -> Separator {
    let mut separator = markup! {
        <Separator orientation={SeparatorOrientation::Vertical} mr_2 h_4 />
    };
    separator.style().align_self = Some(AlignSelf::Center);
    separator
}

/// The height of one of `columns` 16:9 boxes (`aspect-video`) in a grid `width` wide with
/// 16px gaps.
fn video_height(width: Pixels, columns: u16) -> Pixels {
    let gaps = px(16.) * f32::from(columns - 1);
    (width - gaps) / f32::from(columns) * 9. / 16.
}

/// Shows a text column of a menu button: a medium title above an extra-small subtitle.
fn text_column(title: &'static str, subtitle: &'static str) -> impl IntoElement {
    markup! {
        <div flex flex_col flex_1 min_w_0 text_sm line_height={relative(1.25)}>
            <div truncate font_weight={FontWeight::MEDIUM}>{title}</div>
            <div truncate text_xs>{subtitle}</div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn video_boxes_share_the_row_at_16_by_9() {
        assert_eq!(video_height(px(1152.), 3), px(210.));
        assert_eq!(video_height(px(320.), 1), px(180.));
    }
}
