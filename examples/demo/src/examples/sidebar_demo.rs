use gpui::{
    AnyElement, Context, Entity, FontWeight, IntoElement, Render, Window, div, prelude::*, px,
    relative,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

struct Team {
    name: &'static str,
    logo: IconName,
    plan: &'static str,
}

const TEAMS: [Team; 3] = [
    Team {
        name: "Acme Inc",
        logo: IconName::GalleryVerticalEnd,
        plan: "Enterprise",
    },
    Team {
        name: "Acme Corp.",
        logo: IconName::AudioWaveform,
        plan: "Startup",
    },
    Team {
        name: "Evil Corp.",
        logo: IconName::Command,
        plan: "Free",
    },
];

struct NavItem {
    title: &'static str,
    icon: IconName,
    items: &'static [&'static str],
}

const NAV_MAIN: [NavItem; 4] = [
    NavItem {
        title: "Playground",
        icon: IconName::SquareTerminal,
        items: &["History", "Starred", "Settings"],
    },
    NavItem {
        title: "Models",
        icon: IconName::Bot,
        items: &["Genesis", "Explorer", "Quantum"],
    },
    NavItem {
        title: "Documentation",
        icon: IconName::BookOpen,
        items: &["Introduction", "Get Started", "Tutorials", "Changelog"],
    },
    NavItem {
        title: "Settings",
        icon: IconName::Settings2,
        items: &["General", "Team", "Billing", "Limits"],
    },
];

struct Project {
    name: &'static str,
    icon: IconName,
}

const PROJECTS: [Project; 3] = [
    Project {
        name: "Design Engineering",
        icon: IconName::Frame,
    },
    Project {
        name: "Sales & Marketing",
        icon: IconName::ChartPie,
    },
    Project {
        name: "Travel",
        icon: IconName::Map,
    },
];

pub struct SidebarDemo {
    open: bool,
    active_team: usize,
    team_menu_open: bool,
    nav_open: [bool; 4],
    project_menu: Option<usize>,
    user_menu_open: bool,
}

impl SidebarDemo {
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
}

impl Render for SidebarDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <SidebarProvider
                w_full
                h={px(480.)}
                overflow_hidden
                open={self.open}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.open = open;
                    cx.notify();
                })}
                sidebar=<Sidebar collapsible={SidebarCollapsible::Icon}>
                    <SidebarHeader>{team_switcher(self, cx)}</SidebarHeader>
                    <SidebarContent>
                        {nav_main(self, cx)}
                        if self.open {
                            {nav_projects(self, cx)}
                        }
                    </SidebarContent>
                    <SidebarFooter>{nav_user(self, cx)}</SidebarFooter>
                    <SidebarRail />
                </Sidebar>
            >
                <SidebarInset>
                    <div flex flex_none items_center gap_2 h={if self.open { px(64.) } else { px(48.) }}>
                        <div flex items_center gap_2 px_4>
                            <SidebarTrigger ml={px(-4.)} />
                        </div>
                    </div>
                </SidebarInset>
            </SidebarProvider>
        }
    }
}

fn open_colors(button: SidebarMenuButton, open: bool, theme: &Theme) -> SidebarMenuButton {
    button.when(open, |button| {
        button
            .bg(theme.sidebar_accent)
            .text_color(theme.sidebar_accent_foreground)
    })
}

fn text_column(title: &'static str, subtitle: &'static str) -> impl IntoElement {
    markup! {
        <div flex flex_col flex_1 min_w_0 text_sm line_height={relative(1.25)}>
            <div truncate font_weight={FontWeight::MEDIUM}>{title}</div>
            <div truncate text_xs>{subtitle}</div>
        </div>
    }
}

fn team_switcher(demo: &SidebarDemo, cx: &Context<SidebarDemo>) -> impl IntoElement {
    let theme = cx.theme();
    let view = cx.entity();
    let team = &TEAMS[demo.active_team];
    let trigger = markup! {
        <SidebarMenuButton size={SidebarMenuButtonSize::Large}>
            <div
                flex
                flex_none
                items_center
                justify_center
                size_8
                rounded={theme.radius_lg}
                bg={theme.sidebar_primary}
                text_color={theme.sidebar_primary_foreground}
            >
                {Icon::new(team.logo)}
            </div>
            {text_column(team.name, team.plan)}
            {Icon::new(IconName::ChevronsUpDown).ml_auto()}
        </SidebarMenuButton>
    };
    let teams: Vec<DropdownMenuItem> = TEAMS
        .iter()
        .enumerate()
        .map(|(ix, team)| team_item(ix, team, cx.entity(), theme))
        .collect();
    markup! {
        <SidebarMenu>
            <SidebarMenuItem>
                <DropdownMenu
                    open={demo.team_menu_open}
                    on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                        this.team_menu_open = open;
                        cx.notify();
                    })}
                    trigger={open_colors(trigger, demo.team_menu_open, theme)}
                >
                    <DropdownMenuContent
                        side={DropdownMenuSide::Right}
                        align={DropdownMenuAlign::Start}
                        side_offset={px(4.)}
                        min_w={px(224.)}
                        rounded={theme.radius_lg}
                    >
                        <DropdownMenuGroup>
                            <DropdownMenuLabel>"Teams"</DropdownMenuLabel>
                            {..teams}
                        </DropdownMenuGroup>
                        <DropdownMenuSeparator />
                        <DropdownMenuGroup>
                            <DropdownMenuItem gap_2 p_2>
                                <div
                                    flex
                                    items_center
                                    justify_center
                                    size_6
                                    rounded={theme.radius_md}
                                    border_1
                                    border_color={theme.border}
                                >
                                    {Icon::new(IconName::Plus)}
                                </div>
                                <div font_weight={FontWeight::MEDIUM} text_color={theme.muted_foreground}>
                                    "Add team"
                                </div>
                            </DropdownMenuItem>
                        </DropdownMenuGroup>
                    </DropdownMenuContent>
                </DropdownMenu>
            </SidebarMenuItem>
        </SidebarMenu>
    }
}

fn team_item(ix: usize, team: &Team, view: Entity<SidebarDemo>, theme: &Theme) -> DropdownMenuItem {
    markup! {
        <DropdownMenuItem
            id={("team", ix)}
            gap_2
            p_2
            shortcut={format!("⌘{}", ix + 1)}
            on_select={move |_, cx| view.update(cx, |this, cx| {
                this.active_team = ix;
                cx.notify();
            })}
        >
            <div
                flex
                items_center
                justify_center
                size_6
                rounded={theme.radius_md}
                border_1
                border_color={theme.border}
            >
                {Icon::new(team.logo).size(px(14.))}
            </div>
            {team.name}
        </DropdownMenuItem>
    }
}

fn nav_main(demo: &SidebarDemo, cx: &Context<SidebarDemo>) -> impl IntoElement {
    let items: Vec<AnyElement> = NAV_MAIN
        .iter()
        .enumerate()
        .map(|(ix, item)| nav_item(ix, item, demo.nav_open[ix], cx.entity()))
        .collect();
    markup! {
        <SidebarGroup>
            <SidebarGroupLabel>"Platform"</SidebarGroupLabel>
            <SidebarMenu>{..items}</SidebarMenu>
        </SidebarGroup>
    }
}

fn nav_item(ix: usize, item: &NavItem, open: bool, view: Entity<SidebarDemo>) -> AnyElement {
    let chevron = if open {
        IconName::ChevronDown
    } else {
        IconName::ChevronRight
    };
    markup! {
        <Collapsible>
            <SidebarMenuItem>
                <CollapsibleTrigger
                    id={("nav", ix)}
                    w_full
                    open={open}
                    on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                        this.nav_open[ix] = open;
                        cx.notify();
                    })}
                >
                    <SidebarMenuButton id={("nav-button", ix)} tooltip={item.title}>
                        {Icon::new(item.icon)}
                        <div flex_1 min_w_0>{item.title}</div>
                        {Icon::new(chevron)}
                    </SidebarMenuButton>
                </CollapsibleTrigger>
                <CollapsibleContent open={open}>
                    <SidebarMenuSub>
                        for (sub, title) in item.items.iter().enumerate() {
                            <SidebarMenuSubItem>
                                <SidebarMenuSubButton id={("nav-sub", ix * 10 + sub)}>
                                    {*title}
                                </SidebarMenuSubButton>
                            </SidebarMenuSubItem>
                        }
                    </SidebarMenuSub>
                </CollapsibleContent>
            </SidebarMenuItem>
        </Collapsible>
    }
    .into_any_element()
}

fn nav_projects(demo: &SidebarDemo, cx: &Context<SidebarDemo>) -> impl IntoElement {
    let theme = cx.theme();
    let items: Vec<AnyElement> = PROJECTS
        .iter()
        .enumerate()
        .map(|(ix, project)| project_item(ix, project, demo.project_menu, cx))
        .collect();
    markup! {
        <SidebarGroup>
            <SidebarGroupLabel>"Projects"</SidebarGroupLabel>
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

fn project_item(
    ix: usize,
    project: &Project,
    project_menu: Option<usize>,
    cx: &Context<SidebarDemo>,
) -> AnyElement {
    let theme = cx.theme();
    let view = cx.entity();
    let open = project_menu == Some(ix);
    let muted = theme.muted_foreground;
    markup! {
        <SidebarMenuItem
            action=<DropdownMenu
                id={("project-menu", ix)}
                open={open}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.project_menu = open.then_some(ix);
                    cx.notify();
                })}
                trigger=<SidebarMenuAction id={("project-action", ix)} show_on_hover=true expanded={open}>
                    {Icon::new(IconName::Ellipsis)}
                </SidebarMenuAction>
            >
                <DropdownMenuContent
                    side={DropdownMenuSide::Right}
                    align={DropdownMenuAlign::Start}
                    w={px(192.)}
                    rounded={theme.radius_lg}
                >
                    <DropdownMenuItem>
                        {Icon::new(IconName::Folder).text_color(muted)}
                        "View Project"
                    </DropdownMenuItem>
                    <DropdownMenuItem>
                        {Icon::new(IconName::Forward).text_color(muted)}
                        "Share Project"
                    </DropdownMenuItem>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem>
                        {Icon::new(IconName::Trash2).text_color(muted)}
                        "Delete Project"
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        >
            <SidebarMenuButton id={("project", ix)}>
                {Icon::new(project.icon)}
                {project.name}
            </SidebarMenuButton>
        </SidebarMenuItem>
    }
    .into_any_element()
}

fn nav_user(demo: &SidebarDemo, cx: &Context<SidebarDemo>) -> impl IntoElement {
    let theme = cx.theme();
    let view = cx.entity();
    let trigger = markup! {
        <SidebarMenuButton size={SidebarMenuButtonSize::Large}>
            <Avatar image="images/shadcn.jpg" fallback="CN" />
            {text_column("shadcn", "m@example.com")}
            {Icon::new(IconName::ChevronsUpDown).ml_auto()}
        </SidebarMenuButton>
    };
    markup! {
        <SidebarMenu>
            <SidebarMenuItem>
                <DropdownMenu
                    open={demo.user_menu_open}
                    on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                        this.user_menu_open = open;
                        cx.notify();
                    })}
                    trigger={open_colors(trigger, demo.user_menu_open, theme)}
                >
                    <DropdownMenuContent
                        side={DropdownMenuSide::Right}
                        align={DropdownMenuAlign::End}
                        side_offset={px(4.)}
                        min_w={px(224.)}
                        rounded={theme.radius_lg}
                    >
                        <DropdownMenuGroup>
                            <DropdownMenuLabel p_0 font_weight={FontWeight::NORMAL}>
                                <div flex items_center gap_2 px_1 py_1p5 text_sm>
                                    <Avatar image="images/shadcn.jpg" fallback="CN" />
                                    {text_column("shadcn", "m@example.com")}
                                </div>
                            </DropdownMenuLabel>
                        </DropdownMenuGroup>
                        <DropdownMenuSeparator />
                        <DropdownMenuGroup>
                            <DropdownMenuItem>{Icon::new(IconName::Sparkles)} "Upgrade to Pro"</DropdownMenuItem>
                        </DropdownMenuGroup>
                        <DropdownMenuSeparator />
                        <DropdownMenuGroup>
                            <DropdownMenuItem>{Icon::new(IconName::BadgeCheck)} "Account"</DropdownMenuItem>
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
