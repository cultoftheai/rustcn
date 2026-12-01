use gpui::{App, Context, Entity, IntoElement, Render, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct MenubarCheckbox {
    bookmarks: bool,
    code: bool,
    superscript: bool,
}

impl MenubarCheckbox {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            bookmarks: false,
            code: false,
            superscript: false,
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

impl Render for MenubarCheckbox {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <Menubar w={px(288.)}>
                <MenubarMenu trigger="View">
                    <MenubarContent w={px(256.)}>
                        <MenubarCheckboxItem
                            checked={self.bookmarks}
                            on_change={Self::set(&view, |this, checked| this.bookmarks = checked)}
                        >
                            "Always Show Bookmarks Bar"
                        </MenubarCheckboxItem>
                        <MenubarCheckboxItem checked=true>"Always Show Full URLs"</MenubarCheckboxItem>
                        <MenubarSeparator />
                        <MenubarItem inset=true shortcut="⌘R">"Reload"</MenubarItem>
                        <MenubarItem disabled=true inset=true shortcut="⇧⌘R">"Force Reload"</MenubarItem>
                    </MenubarContent>
                </MenubarMenu>
                <MenubarMenu trigger="Format">
                    <MenubarContent>
                        <MenubarCheckboxItem checked=true>"Strikethrough"</MenubarCheckboxItem>
                        <MenubarCheckboxItem
                            checked={self.code}
                            on_change={Self::set(&view, |this, checked| this.code = checked)}
                        >
                            "Code"
                        </MenubarCheckboxItem>
                        <MenubarCheckboxItem
                            checked={self.superscript}
                            on_change={Self::set(&view, |this, checked| this.superscript = checked)}
                        >
                            "Superscript"
                        </MenubarCheckboxItem>
                    </MenubarContent>
                </MenubarMenu>
            </Menubar>
        }
    }
}
