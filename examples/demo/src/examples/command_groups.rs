use gpui::{Context, IntoElement, Render, Window, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct CommandGroups {
    open: bool,
}

impl CommandGroups {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for CommandGroups {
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
                            <CommandGroup heading="Suggestions">
                                <CommandItem>
                                    {Icon::new(IconName::Calendar)}
                                    "Calendar"
                                </CommandItem>
                                <CommandItem>
                                    {Icon::new(IconName::Smile)}
                                    "Search Emoji"
                                </CommandItem>
                                <CommandItem>
                                    {Icon::new(IconName::Calculator)}
                                    "Calculator"
                                </CommandItem>
                            </CommandGroup>
                            <CommandSeparator />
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
