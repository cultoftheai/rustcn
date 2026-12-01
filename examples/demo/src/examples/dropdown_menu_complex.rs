use gpui::{App, Context, Entity, IntoElement, Render, SharedString, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct DropdownMenuComplex {
    open: bool,
    email: bool,
    sms: bool,
    push: bool,
    theme: SharedString,
}

impl DropdownMenuComplex {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            open: false,
            email: true,
            sms: false,
            push: true,
            theme: "light".into(),
        }
    }

    fn set<T: 'static>(
        view: &Entity<Self>,
        apply: fn(&mut Self, T),
    ) -> impl Fn(T, &mut Window, &mut App) + 'static {
        let view = view.clone();
        move |value, _, cx| {
            view.update(cx, |this, cx| {
                apply(this, value);
                cx.notify();
            })
        }
    }
}

impl Render for DropdownMenuComplex {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <DropdownMenu
                open={self.open}
                on_open_change={Self::set(&view, |this, open| this.open = open)}
                trigger=<Button variant={ButtonVariant::Outline} expanded={self.open}>"Complex Menu"</Button>
            >
                <DropdownMenuContent w={px(176.)}>
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"File"</DropdownMenuLabel>
                        <DropdownMenuItem shortcut="⌘N">{Icon::new(IconName::File)} "New File"</DropdownMenuItem>
                        <DropdownMenuItem shortcut="⇧⌘N">{Icon::new(IconName::Folder)} "New Folder"</DropdownMenuItem>
                        <DropdownMenuSub trigger=<DropdownMenuSubTrigger>{Icon::new(IconName::FolderOpen)} "Open Recent"</DropdownMenuSubTrigger>>
                            <DropdownMenuGroup>
                                <DropdownMenuLabel>"Recent Projects"</DropdownMenuLabel>
                                <DropdownMenuItem>{Icon::new(IconName::FileCode)} "Project Alpha"</DropdownMenuItem>
                                <DropdownMenuItem>{Icon::new(IconName::FileCode)} "Project Beta"</DropdownMenuItem>
                                <DropdownMenuSub trigger=<DropdownMenuSubTrigger>{Icon::new(IconName::Ellipsis)} "More Projects"</DropdownMenuSubTrigger>>
                                    <DropdownMenuItem>{Icon::new(IconName::FileCode)} "Project Gamma"</DropdownMenuItem>
                                    <DropdownMenuItem>{Icon::new(IconName::FileCode)} "Project Delta"</DropdownMenuItem>
                                </DropdownMenuSub>
                            </DropdownMenuGroup>
                            <DropdownMenuSeparator />
                            <DropdownMenuGroup>
                                <DropdownMenuItem>{Icon::new(IconName::FolderSearch)} "Browse..."</DropdownMenuItem>
                            </DropdownMenuGroup>
                        </DropdownMenuSub>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem shortcut="⌘S">{Icon::new(IconName::Save)} "Save"</DropdownMenuItem>
                        <DropdownMenuItem shortcut="⇧⌘E">{Icon::new(IconName::Download)} "Export"</DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"View"</DropdownMenuLabel>
                        <DropdownMenuCheckboxItem
                            checked={self.email}
                            on_change={Self::set(&view, |this, checked| this.email = checked)}
                        >
                            {Icon::new(IconName::Eye)}
                            "Show Sidebar"
                        </DropdownMenuCheckboxItem>
                        <DropdownMenuCheckboxItem
                            checked={self.sms}
                            on_change={Self::set(&view, |this, checked| this.sms = checked)}
                        >
                            {Icon::new(IconName::PanelsTopLeft)}
                            "Show Status Bar"
                        </DropdownMenuCheckboxItem>
                        <DropdownMenuSub trigger=<DropdownMenuSubTrigger>{Icon::new(IconName::Palette)} "Theme"</DropdownMenuSubTrigger>>
                            <DropdownMenuGroup>
                                <DropdownMenuLabel>"Appearance"</DropdownMenuLabel>
                                <DropdownMenuRadioGroup
                                    value={self.theme.clone()}
                                    on_change={Self::set(&view, |this, theme| this.theme = theme)}
                                >
                                    <DropdownMenuRadioItem value="light">{Icon::new(IconName::Sun)} "Light"</DropdownMenuRadioItem>
                                    <DropdownMenuRadioItem value="dark">{Icon::new(IconName::Moon)} "Dark"</DropdownMenuRadioItem>
                                    <DropdownMenuRadioItem value="system">{Icon::new(IconName::Monitor)} "System"</DropdownMenuRadioItem>
                                </DropdownMenuRadioGroup>
                            </DropdownMenuGroup>
                        </DropdownMenuSub>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"Account"</DropdownMenuLabel>
                        <DropdownMenuItem shortcut="⇧⌘P">{Icon::new(IconName::User)} "Profile"</DropdownMenuItem>
                        <DropdownMenuItem>{Icon::new(IconName::CreditCard)} "Billing"</DropdownMenuItem>
                        <DropdownMenuSub trigger=<DropdownMenuSubTrigger>{Icon::new(IconName::Settings)} "Settings"</DropdownMenuSubTrigger>>
                            <DropdownMenuGroup>
                                <DropdownMenuLabel>"Preferences"</DropdownMenuLabel>
                                <DropdownMenuItem>{Icon::new(IconName::Keyboard)} "Keyboard Shortcuts"</DropdownMenuItem>
                                <DropdownMenuItem>{Icon::new(IconName::Languages)} "Language"</DropdownMenuItem>
                                <DropdownMenuSub trigger=<DropdownMenuSubTrigger>{Icon::new(IconName::Bell)} "Notifications"</DropdownMenuSubTrigger>>
                                    <DropdownMenuGroup>
                                        <DropdownMenuLabel>"Notification Types"</DropdownMenuLabel>
                                        <DropdownMenuCheckboxItem
                                            checked={self.push}
                                            on_change={Self::set(&view, |this, checked| this.push = checked)}
                                        >
                                            {Icon::new(IconName::Bell)}
                                            "Push Notifications"
                                        </DropdownMenuCheckboxItem>
                                        <DropdownMenuCheckboxItem
                                            checked={self.email}
                                            on_change={Self::set(&view, |this, checked| this.email = checked)}
                                        >
                                            {Icon::new(IconName::Mail)}
                                            "Email Notifications"
                                        </DropdownMenuCheckboxItem>
                                    </DropdownMenuGroup>
                                </DropdownMenuSub>
                            </DropdownMenuGroup>
                            <DropdownMenuSeparator />
                            <DropdownMenuGroup>
                                <DropdownMenuItem>{Icon::new(IconName::Shield)} "Privacy & Security"</DropdownMenuItem>
                            </DropdownMenuGroup>
                        </DropdownMenuSub>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuGroup>
                        <DropdownMenuItem>{Icon::new(IconName::CircleQuestionMark)} "Help & Support"</DropdownMenuItem>
                        <DropdownMenuItem>{Icon::new(IconName::FileText)} "Documentation"</DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuGroup>
                        <DropdownMenuItem variant={DropdownMenuItemVariant::Destructive} shortcut="⇧⌘Q">{Icon::new(IconName::LogOut)} "Sign Out"</DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        }
    }
}
