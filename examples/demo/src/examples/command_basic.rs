use gpui::{Context, IntoElement, Render, Window, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct CommandBasic {
    open: bool,
}

impl CommandBasic {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for CommandBasic {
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
                                <CommandItem>"Calendar"</CommandItem>
                                <CommandItem>"Search Emoji"</CommandItem>
                                <CommandItem>"Calculator"</CommandItem>
                            </CommandGroup>
                        </CommandList>
                    </Command>
                </CommandDialog>
            </div>
        }
    }
}
