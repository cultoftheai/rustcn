//! The inset sidebar of the block (`app-sidebar.tsx`, `nav-main.tsx`, `nav-documents.tsx`,
//! `nav-secondary.tsx`, `nav-user.tsx`).

use gpui::{AnyElement, Context, FontWeight, Hsla, IntoElement, div, prelude::*, px, relative};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use super::{Dashboard01, SIDEBAR_WIDTH};

/// A link of the sidebar: its title and icon.
struct NavItem {
    title: &'static str,
    icon: IconName,
}

const NAV_MAIN: [NavItem; 5] = [
    NavItem {
        title: "Dashboard",
        icon: IconName::LayoutDashboard,
    },
    NavItem {
        title: "Lifecycle",
        icon: IconName::List,
    },
    NavItem {
        title: "Analytics",
        icon: IconName::ChartBar,
    },
    NavItem {
        title: "Projects",
        icon: IconName::Folder,
    },
    NavItem {
        title: "Team",
        icon: IconName::Users,
    },
];

const DOCUMENTS: [NavItem; 3] = [
    NavItem {
        title: "Data Library",
        icon: IconName::Database,
    },
    NavItem {
        title: "Reports",
        icon: IconName::FileChartColumn,
    },
    NavItem {
        title: "Word Assistant",
        icon: IconName::File,
    },
];

const NAV_SECONDARY: [NavItem; 3] = [
    NavItem {
        title: "Settings",
        icon: IconName::Settings2,
    },
    NavItem {
        title: "Get Help",
        icon: IconName::CircleQuestionMark,
    },
    NavItem {
        title: "Search",
        icon: IconName::Search,
    },
];

/// The user of the footer menu.
const USER_NAME: &str = "shadcn";
const USER_EMAIL: &str = "m@example.com";
const USER_AVATAR: &str = "images/shadcn.jpg";

/// The 288px inset sidebar, collapsing off the window.
pub(super) fn app_sidebar(dashboard: &Dashboard01, cx: &Context<Dashboard01>) -> Sidebar {
    markup! {
        <Sidebar
            variant={SidebarVariant::Inset}
            collapsible={SidebarCollapsible::Offcanvas}
            width={SIDEBAR_WIDTH}
        >
            <SidebarHeader>{brand(cx)}</SidebarHeader>
            <SidebarContent>
                {nav_main(cx)}
                {nav_documents(dashboard, cx)}
                {nav_secondary()}
            </SidebarContent>
            <SidebarFooter>{nav_user(dashboard, cx)}</SidebarFooter>
        </Sidebar>
    }
}

/// The "Acme Inc." logo button.
fn brand(cx: &Context<Dashboard01>) -> impl IntoElement {
    let theme = cx.theme();
    markup! {
        <SidebarMenu>
            <SidebarMenuItem>
                <SidebarMenuButton p_1p5>
                    {Icon::new(IconName::Command).size_5()}
                    <div text_size={theme.text_base} font_weight={FontWeight::SEMIBOLD}>"Acme Inc."</div>
                </SidebarMenuButton>
            </SidebarMenuItem>
        </SidebarMenu>
    }
}

/// The "Quick Create" button with the inbox button beside it, then the main links.
fn nav_main(cx: &Context<Dashboard01>) -> impl IntoElement {
    let theme = cx.theme();
    markup! {
        <SidebarGroup>
            <SidebarGroupContent flex flex_col gap_2>
                <SidebarMenu>
                    <SidebarMenuItem flex items_center gap_2>
                        <SidebarMenuButton
                            tooltip="Quick Create"
                            min_w_8
                            bg={theme.primary}
                            text_color={theme.primary_foreground}
                            hover_bg={theme.primary.opacity(0.9)}
                            hover_text_color={theme.primary_foreground}
                        >
                            {Icon::new(IconName::CirclePlus)}
                            "Quick Create"
                        </SidebarMenuButton>
                        <Button variant={ButtonVariant::Outline} size={ButtonSize::Icon} w_8 h_8 flex_none>
                            {Icon::new(IconName::Mail)}
                        </Button>
                    </SidebarMenuItem>
                </SidebarMenu>
                <SidebarMenu>
                    for (ix, item) in NAV_MAIN.iter().enumerate() {
                        <SidebarMenuItem>
                            <SidebarMenuButton id={("nav-main", ix)} tooltip={item.title}>
                                {Icon::new(item.icon)}
                                {item.title}
                            </SidebarMenuButton>
                        </SidebarMenuItem>
                    }
                </SidebarMenu>
            </SidebarGroupContent>
        </SidebarGroup>
    }
}

/// The "Documents" group: one link per document with a menu shown on hover, and "More".
fn nav_documents(dashboard: &Dashboard01, cx: &Context<Dashboard01>) -> impl IntoElement {
    let theme = cx.theme();
    let items: Vec<AnyElement> = DOCUMENTS
        .iter()
        .enumerate()
        .map(|(ix, item)| document_item(ix, item, dashboard.document_menu, cx))
        .collect();
    markup! {
        <SidebarGroup>
            <SidebarGroupLabel>"Documents"</SidebarGroupLabel>
            <SidebarMenu>
                {..items}
                <SidebarMenuItem>
                    <SidebarMenuButton text_color={theme.sidebar_foreground.opacity(0.7)}>
                        {Icon::new(IconName::Ellipsis)}
                        "More"
                    </SidebarMenuButton>
                </SidebarMenuItem>
            </SidebarMenu>
        </SidebarGroup>
    }
}

fn document_item(
    ix: usize,
    item: &NavItem,
    document_menu: Option<usize>,
    cx: &Context<Dashboard01>,
) -> AnyElement {
    let theme = cx.theme();
    let view = cx.entity();
    let open = document_menu == Some(ix);
    markup! {
        <SidebarMenuItem
            action=<DropdownMenu
                id={("document-menu", ix)}
                open={open}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.document_menu = open.then_some(ix);
                    cx.notify();
                })}
                trigger=<SidebarMenuAction
                    id={("document-action", ix)}
                    show_on_hover=true
                    expanded={open}
                    when={open, |action| action.bg(theme.muted)}
                >
                    {Icon::new(IconName::Ellipsis)}
                </SidebarMenuAction>
            >
                <DropdownMenuContent
                    side={DropdownMenuSide::Right}
                    align={DropdownMenuAlign::Start}
                    w={px(96.)}
                >
                    <DropdownMenuGroup>
                        <DropdownMenuItem>{Icon::new(IconName::Folder)} "Open"</DropdownMenuItem>
                        <DropdownMenuItem>{Icon::new(IconName::Share)} "Share"</DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuGroup>
                        <DropdownMenuItem variant={DropdownMenuItemVariant::Destructive}>
                            {Icon::new(IconName::Trash2)}
                            "Delete"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        >
            <SidebarMenuButton id={("document", ix)}>
                {Icon::new(item.icon)}
                {item.title}
            </SidebarMenuButton>
        </SidebarMenuItem>
    }
    .into_any_element()
}

/// Settings, Get Help and Search, pinned to the bottom of the content.
fn nav_secondary() -> impl IntoElement {
    markup! {
        <SidebarGroup mt_auto>
            <SidebarGroupContent>
                <SidebarMenu>
                    for (ix, item) in NAV_SECONDARY.iter().enumerate() {
                        <SidebarMenuItem>
                            <SidebarMenuButton id={("nav-secondary", ix)}>
                                {Icon::new(item.icon)}
                                {item.title}
                            </SidebarMenuButton>
                        </SidebarMenuItem>
                    }
                </SidebarMenu>
            </SidebarGroupContent>
        </SidebarGroup>
    }
}

/// The user button of the footer and its account menu.
fn nav_user(dashboard: &Dashboard01, cx: &Context<Dashboard01>) -> impl IntoElement {
    let theme = cx.theme();
    let view = cx.entity();
    let open = dashboard.user_menu_open;
    markup! {
        <SidebarMenu>
            <SidebarMenuItem>
                <DropdownMenu
                    open={open}
                    on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                        this.user_menu_open = open;
                        cx.notify();
                    })}
                    trigger=<SidebarMenuButton
                        size={SidebarMenuButtonSize::Large}
                        when={open, |button| button.bg(theme.muted)}
                    >
                        <Avatar image={USER_AVATAR} fallback="CN" grayscale=true />
                        {user_text(theme.foreground.opacity(0.7))}
                        {Icon::new(IconName::EllipsisVertical).ml_auto()}
                    </SidebarMenuButton>
                >
                    <DropdownMenuContent
                        side={DropdownMenuSide::Right}
                        align={DropdownMenuAlign::End}
                        side_offset={px(4.)}
                        min_w={px(224.)}
                    >
                        <DropdownMenuGroup>
                            <DropdownMenuLabel p_0 font_weight={FontWeight::NORMAL}>
                                <div flex items_center gap_2 px_1 py_1p5 text_size={theme.text_sm}>
                                    <Avatar image={USER_AVATAR} fallback="CN" />
                                    {user_text(theme.muted_foreground)}
                                </div>
                            </DropdownMenuLabel>
                        </DropdownMenuGroup>
                        <DropdownMenuSeparator />
                        <DropdownMenuGroup>
                            <DropdownMenuItem>{Icon::new(IconName::CircleUserRound)} "Account"</DropdownMenuItem>
                            <DropdownMenuItem>{Icon::new(IconName::CreditCard)} "Billing"</DropdownMenuItem>
                            <DropdownMenuItem>{Icon::new(IconName::Bell)} "Notifications"</DropdownMenuItem>
                        </DropdownMenuGroup>
                        <DropdownMenuSeparator />
                        <DropdownMenuGroup>
                            <DropdownMenuItem>{Icon::new(IconName::LogOut)} "Log out"</DropdownMenuItem>
                        </DropdownMenuGroup>
                    </DropdownMenuContent>
                </DropdownMenu>
            </SidebarMenuItem>
        </SidebarMenu>
    }
}

/// The name and, under it, the email of the user in `email_color`.
fn user_text(email_color: Hsla) -> impl IntoElement {
    markup! {
        <div flex flex_col flex_1 min_w_0 line_height={relative(1.25)}>
            <div truncate font_weight={FontWeight::MEDIUM}>{USER_NAME}</div>
            <div truncate text_xs text_color={email_color}>{USER_EMAIL}</div>
        </div>
    }
}
