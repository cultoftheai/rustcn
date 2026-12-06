//! A settings page in the dashboard-01 shell, built by following the rustcn skill: the shell,
//! sidebar and header of dashboard-01, and a body of `Tabs` with one `Card` per tab. shadcn has
//! no settings block, so there is no preview to compare with.

mod account;
mod app_sidebar;
mod appearance;
mod layout;
mod notifications;

use gpui::{App, Context, Entity, FontWeight, IntoElement, Pixels, Render, SharedString, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use layout::Layout;

/// The width of the sidebar (`--sidebar-width: calc(var(--spacing) * 72)`).
const SIDEBAR_WIDTH: Pixels = px(288.);

/// The height of the site header (`--header-height: calc(var(--spacing) * 12)`).
const HEADER_HEIGHT: Pixels = px(48.);

/// The settings page.
pub struct Settings {
    sidebar_open: bool,
    document_menu: Option<usize>,
    user_menu_open: bool,
    tab: SharedString,
    name: Entity<InputState>,
    email: Entity<InputState>,
    bio: Entity<TextareaState>,
    email_invalid: bool,
    notifications: [bool; notifications::COUNT],
}

impl Settings {
    /// Creates the page on the Account tab, with the sidebar open and a filled in profile.
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            sidebar_open: true,
            document_menu: None,
            user_menu_open: false,
            tab: "account".into(),
            name: text_input("shadcn", cx),
            email: text_input("m@example.com", cx),
            bio: cx.new(|cx| {
                let mut bio = TextareaState::new(cx);
                bio.set_text("I own a computer.", cx);
                bio
            }),
            email_invalid: false,
            notifications: notifications::DEFAULTS,
        }
    }

    /// The page under the header: the heading and the tabs.
    fn page_body(&self, layout: Layout, cx: &Context<Self>) -> impl IntoElement {
        let spacing = if layout.medium() { px(24.) } else { px(16.) };
        let view = cx.entity();
        markup! {
            <div flex_none flex flex_col gap={spacing} py={spacing} px={layout.padding()}>
                <div flex flex_col gap_1>
                    <Typography variant={TypographyVariant::H3}>"Settings"</Typography>
                    <Typography variant={TypographyVariant::Muted}>
                        "Manage your profile, notifications and appearance."
                    </Typography>
                </div>
                <Tabs
                    max_w={px(672.)}
                    value={self.tab.clone()}
                    on_change={move |tab, _, cx| view.update(cx, |this, cx| {
                        this.tab = tab;
                        cx.notify();
                    })}
                >
                    <TabsList>
                        <TabsTrigger value="account">"Account"</TabsTrigger>
                        <TabsTrigger value="notifications">"Notifications"</TabsTrigger>
                        <TabsTrigger value="appearance">"Appearance"</TabsTrigger>
                    </TabsList>
                    <TabsContent value="account">{account::account_card(self, cx)}</TabsContent>
                    <TabsContent value="notifications">
                        {notifications::notifications_card(self, cx)}
                    </TabsContent>
                    <TabsContent value="appearance">
                        {appearance::appearance_card(self, cx)}
                    </TabsContent>
                </Tabs>
            </div>
        }
    }
}

impl Render for Settings {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let layout = Layout::new(window.viewport_size().width);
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
                    <ScrollArea flex_1 min_h_0>
                        <div flex_none flex flex_col>
                            {site_header(layout, cx)}
                            {self.page_body(layout, cx)}
                        </div>
                    </ScrollArea>
                </SidebarInset>
            </SidebarProvider>
        }
    }
}

/// A text input state holding `text`.
fn text_input(text: &'static str, cx: &mut Context<Settings>) -> Entity<InputState> {
    cx.new(|cx| {
        let mut input = InputState::new(cx);
        input.set_text(text, cx);
        input
    })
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
                <div text_size={theme.text_base} font_weight={FontWeight::MEDIUM}>"Settings"</div>
            </div>
        </div>
    }
}
