use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn menubar_submenu() -> impl IntoElement {
    markup! {
        <Menubar w={px(288.)}>
            <MenubarMenu trigger="File">
                <MenubarContent>
                    <MenubarSub trigger=<MenubarSubTrigger>"Share"</MenubarSubTrigger>>
                        <MenubarItem>"Email link"</MenubarItem>
                        <MenubarItem>"Messages"</MenubarItem>
                        <MenubarItem>"Notes"</MenubarItem>
                    </MenubarSub>
                    <MenubarSeparator />
                    <MenubarItem shortcut="⌘P">"Print..."</MenubarItem>
                </MenubarContent>
            </MenubarMenu>
            <MenubarMenu trigger="Edit">
                <MenubarContent>
                    <MenubarItem shortcut="⌘Z">"Undo"</MenubarItem>
                    <MenubarItem shortcut="⇧⌘Z">"Redo"</MenubarItem>
                    <MenubarSeparator />
                    <MenubarSub trigger=<MenubarSubTrigger>"Find"</MenubarSubTrigger>>
                        <MenubarItem>"Find..."</MenubarItem>
                        <MenubarItem>"Find Next"</MenubarItem>
                        <MenubarItem>"Find Previous"</MenubarItem>
                    </MenubarSub>
                    <MenubarSeparator />
                    <MenubarItem>"Cut"</MenubarItem>
                    <MenubarItem>"Copy"</MenubarItem>
                    <MenubarItem>"Paste"</MenubarItem>
                </MenubarContent>
            </MenubarMenu>
        </Menubar>
    }
}
