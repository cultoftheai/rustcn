use gpui::{App, Context, Entity, IntoElement, Render, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct MenubarDemo {
    bookmarks: bool,
}

impl MenubarDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { bookmarks: false }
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

impl Render for MenubarDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <Menubar w={px(288.)}>
                <MenubarMenu trigger="File">
                    <MenubarContent>
                        <MenubarGroup>
                            <MenubarItem shortcut="⌘T">"New Tab"</MenubarItem>
                            <MenubarItem shortcut="⌘N">"New Window"</MenubarItem>
                            <MenubarItem disabled=true>"New Incognito Window"</MenubarItem>
                        </MenubarGroup>
                        <MenubarSeparator />
                        <MenubarGroup>
                            <MenubarSub trigger=<MenubarSubTrigger>"Share"</MenubarSubTrigger>>
                                <MenubarGroup>
                                    <MenubarItem>"Email link"</MenubarItem>
                                    <MenubarItem>"Messages"</MenubarItem>
                                    <MenubarItem>"Notes"</MenubarItem>
                                </MenubarGroup>
                            </MenubarSub>
                        </MenubarGroup>
                        <MenubarSeparator />
                        <MenubarGroup>
                            <MenubarItem shortcut="⌘P">"Print..."</MenubarItem>
                        </MenubarGroup>
                    </MenubarContent>
                </MenubarMenu>
                <MenubarMenu trigger="Edit">
                    <MenubarContent>
                        <MenubarGroup>
                            <MenubarItem shortcut="⌘Z">"Undo"</MenubarItem>
                            <MenubarItem shortcut="⇧⌘Z">"Redo"</MenubarItem>
                        </MenubarGroup>
                        <MenubarSeparator />
                        <MenubarGroup>
                            <MenubarSub trigger=<MenubarSubTrigger>"Find"</MenubarSubTrigger>>
                                <MenubarGroup>
                                    <MenubarItem>"Search the web"</MenubarItem>
                                </MenubarGroup>
                                <MenubarSeparator />
                                <MenubarGroup>
                                    <MenubarItem>"Find..."</MenubarItem>
                                    <MenubarItem>"Find Next"</MenubarItem>
                                    <MenubarItem>"Find Previous"</MenubarItem>
                                </MenubarGroup>
                            </MenubarSub>
                        </MenubarGroup>
                        <MenubarSeparator />
                        <MenubarGroup>
                            <MenubarItem>"Cut"</MenubarItem>
                            <MenubarItem>"Copy"</MenubarItem>
                            <MenubarItem>"Paste"</MenubarItem>
                        </MenubarGroup>
                    </MenubarContent>
                </MenubarMenu>
                <MenubarMenu trigger="View">
                    <MenubarContent w={px(176.)}>
                        <MenubarGroup>
                            <MenubarCheckboxItem
                                checked={self.bookmarks}
                                on_change={Self::set(&view, |this, checked| this.bookmarks = checked)}
                            >
                                "Bookmarks Bar"
                            </MenubarCheckboxItem>
                            <MenubarCheckboxItem checked=true>"Full URLs"</MenubarCheckboxItem>
                        </MenubarGroup>
                        <MenubarSeparator />
                        <MenubarGroup>
                            <MenubarItem inset=true shortcut="⌘R">"Reload"</MenubarItem>
                            <MenubarItem disabled=true inset=true shortcut="⇧⌘R">"Force Reload"</MenubarItem>
                        </MenubarGroup>
                        <MenubarSeparator />
                        <MenubarGroup>
                            <MenubarItem inset=true>"Toggle Fullscreen"</MenubarItem>
                        </MenubarGroup>
                        <MenubarSeparator />
                        <MenubarGroup>
                            <MenubarItem inset=true>"Hide Sidebar"</MenubarItem>
                        </MenubarGroup>
                    </MenubarContent>
                </MenubarMenu>
                <MenubarMenu trigger="Profiles">
                    <MenubarContent>
                        <MenubarRadioGroup value="benoit">
                            <MenubarRadioItem value="andy">"Andy"</MenubarRadioItem>
                            <MenubarRadioItem value="benoit">"Benoit"</MenubarRadioItem>
                            <MenubarRadioItem value="Luis">"Luis"</MenubarRadioItem>
                        </MenubarRadioGroup>
                        <MenubarSeparator />
                        <MenubarGroup>
                            <MenubarItem inset=true>"Edit..."</MenubarItem>
                        </MenubarGroup>
                        <MenubarSeparator />
                        <MenubarGroup>
                            <MenubarItem inset=true>"Add Profile..."</MenubarItem>
                        </MenubarGroup>
                    </MenubarContent>
                </MenubarMenu>
            </Menubar>
        }
    }
}
