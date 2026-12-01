use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn menubar_icons() -> impl IntoElement {
    markup! {
        <Menubar w={px(288.)}>
            <MenubarMenu trigger="File">
                <MenubarContent>
                    <MenubarItem shortcut="⌘N">{Icon::new(IconName::File)} "New File"</MenubarItem>
                    <MenubarItem>{Icon::new(IconName::Folder)} "Open Folder"</MenubarItem>
                    <MenubarSeparator />
                    <MenubarItem shortcut="⌘S">{Icon::new(IconName::Save)} "Save"</MenubarItem>
                </MenubarContent>
            </MenubarMenu>
            <MenubarMenu trigger="More">
                <MenubarContent>
                    <MenubarGroup>
                        <MenubarItem>{Icon::new(IconName::Settings)} "Settings"</MenubarItem>
                        <MenubarItem>{Icon::new(IconName::CircleQuestionMark)} "Help"</MenubarItem>
                        <MenubarSeparator />
                        <MenubarItem variant={MenubarItemVariant::Destructive}>{Icon::new(IconName::Trash)} "Delete"</MenubarItem>
                    </MenubarGroup>
                </MenubarContent>
            </MenubarMenu>
        </Menubar>
    }
}
