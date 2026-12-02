use gpui::{Context, IntoElement, Render, Window, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct CommandShortcuts {
    open: bool,
}

impl CommandShortcuts {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for CommandShortcuts {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <div flex flex_col gap_4 items_start>
                <Button
                    variant={ButtonVariant::Outline}
                    on:click={cx.listener(|this, _, _, cx| {
                        this.open = true;
                        cx.notify();
                    })}
                >
                    "Open Menu"
                </Button>
                <CommandDialog
                    open={self.open}
                    on_close={move |_, cx| {
                        view.update(cx, |this, cx| {
                            this.open = false;
                            cx.notify();
                        })
                    }}
                >
                    <Command>
                        <CommandInput placeholder="Type a command or search..." />
                        <CommandList>
                            <CommandEmpty>"No results found."</CommandEmpty>
                            <CommandGroup heading="Settings">
                                <CommandItem shortcut="⌘P">
                                    {Icon::new(IconName::User)}
                                    "Profile"
                                </CommandItem>
                                <CommandItem shortcut="⌘B">
                                    {Icon::new(IconName::CreditCard)}
                                    "Billing"
                                </CommandItem>
                                <CommandItem shortcut="⌘S">
                                    {Icon::new(IconName::Settings)}
                                    "Settings"
                                </CommandItem>
                            </CommandGroup>
                        </CommandList>
                    </Command>
                </CommandDialog>
            </div>
        }
    }
}
