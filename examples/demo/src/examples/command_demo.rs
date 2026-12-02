use gpui::{App, IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn command_demo(cx: &App) -> impl IntoElement {
    markup! {
        <Command max_w={px(384.)} border_1 border_color={cx.theme().border}>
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
                    <CommandItem disabled={true}>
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
    }
}
