//! The team switcher in the sidebar header.

use gpui::{Context, Entity, FontWeight, IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use super::data::{TEAMS, Team};
use super::{Sidebar07, text_column};

/// The active team as a large menu button that opens the menu of teams.
pub fn team_switcher(block: &Sidebar07, cx: &Context<Sidebar07>) -> impl IntoElement {
    let theme = cx.theme();
    let view = cx.entity();
    let open = block.team_menu_open;
    let teams: Vec<DropdownMenuItem> = TEAMS
        .iter()
        .enumerate()
        .map(|(ix, team)| team_item(ix, team, cx.entity(), theme))
        .collect();
    markup! {
        <SidebarMenu>
            <SidebarMenuItem>
                <DropdownMenu
                    open={open}
                    on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                        this.team_menu_open = open;
                        cx.notify();
                    })}
                    trigger={trigger(&TEAMS[block.active_team], open, theme)}
                >
                    <DropdownMenuContent
                        side={DropdownMenuSide::Right}
                        align={DropdownMenuAlign::Start}
                        side_offset={px(4.)}
                        w_auto
                    >
                        <DropdownMenuGroup>
                            <DropdownMenuLabel>"Teams"</DropdownMenuLabel>
                            {..teams}
                        </DropdownMenuGroup>
                        <DropdownMenuSeparator />
                        <DropdownMenuGroup>
                            <DropdownMenuItem gap_2 p_2>
                                {logo_box(Icon::new(IconName::Plus), theme)}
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

/// The large menu button of the active team, in the accent colors while its menu is open.
fn trigger(team: &Team, open: bool, theme: &Theme) -> SidebarMenuButton {
    markup! {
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
    }
    .when(open, |button| {
        button
            .bg(theme.sidebar_accent)
            .text_color(theme.sidebar_accent_foreground)
    })
}

/// The menu item that makes `team` the active team.
fn team_item(ix: usize, team: &Team, view: Entity<Sidebar07>, theme: &Theme) -> DropdownMenuItem {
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
            {logo_box(Icon::new(team.logo), theme)}
            {team.name}
        </DropdownMenuItem>
    }
}

/// A 24px bordered box around a team logo.
fn logo_box(logo: Icon, theme: &Theme) -> impl IntoElement {
    markup! {
        <div flex items_center justify_center size_6 rounded={theme.radius_md} border_1 border_color={theme.border}>
            {logo}
        </div>
    }
}
