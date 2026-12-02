use gpui::{Context, IntoElement, Render, Window, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct CommandScrollable {
    open: bool,
}

impl CommandScrollable {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for CommandScrollable {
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
                            <CommandGroup heading="Navigation">
                                <CommandItem shortcut="⌘H">
                                    {Icon::new(IconName::House)}
                                    "Home"
                                </CommandItem>
                                <CommandItem shortcut="⌘I">
                                    {Icon::new(IconName::Inbox)}
                                    "Inbox"
                                </CommandItem>
                                <CommandItem shortcut="⌘D">
                                    {Icon::new(IconName::FileText)}
                                    "Documents"
                                </CommandItem>
                                <CommandItem shortcut="⌘F">
                                    {Icon::new(IconName::Folder)}
                                    "Folders"
                                </CommandItem>
                            </CommandGroup>
                            <CommandSeparator />
                            <CommandGroup heading="Actions">
                                <CommandItem shortcut="⌘N">
                                    {Icon::new(IconName::Plus)}
                                    "New File"
                                </CommandItem>
                                <CommandItem shortcut="⇧⌘N">
                                    {Icon::new(IconName::FolderPlus)}
                                    "New Folder"
                                </CommandItem>
                                <CommandItem shortcut="⌘C">
                                    {Icon::new(IconName::Copy)}
                                    "Copy"
                                </CommandItem>
                                <CommandItem shortcut="⌘X">
                                    {Icon::new(IconName::Scissors)}
                                    "Cut"
                                </CommandItem>
                                <CommandItem shortcut="⌘V">
                                    {Icon::new(IconName::ClipboardPaste)}
                                    "Paste"
                                </CommandItem>
                                <CommandItem shortcut="⌫">
                                    {Icon::new(IconName::Trash)}
                                    "Delete"
                                </CommandItem>
                            </CommandGroup>
                            <CommandSeparator />
                            <CommandGroup heading="View">
                                <CommandItem>
                                    {Icon::new(IconName::LayoutGrid)}
                                    "Grid View"
                                </CommandItem>
                                <CommandItem>
                                    {Icon::new(IconName::List)}
                                    "List View"
                                </CommandItem>
                                <CommandItem shortcut="⌘+">
                                    {Icon::new(IconName::ZoomIn)}
                                    "Zoom In"
                                </CommandItem>
                                <CommandItem shortcut="⌘-">
                                    {Icon::new(IconName::ZoomOut)}
                                    "Zoom Out"
                                </CommandItem>
                            </CommandGroup>
                            <CommandSeparator />
                            <CommandGroup heading="Account">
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
                                <CommandItem>
                                    {Icon::new(IconName::Bell)}
                                    "Notifications"
                                </CommandItem>
                                <CommandItem>
                                    {Icon::new(IconName::CircleQuestionMark)}
                                    "Help & Support"
                                </CommandItem>
                            </CommandGroup>
                            <CommandSeparator />
                            <CommandGroup heading="Tools">
                                <CommandItem>
                                    {Icon::new(IconName::Calculator)}
                                    "Calculator"
                                </CommandItem>
                                <CommandItem>
                                    {Icon::new(IconName::Calendar)}
                                    "Calendar"
                                </CommandItem>
                                <CommandItem>
                                    {Icon::new(IconName::Image)}
                                    "Image Editor"
                                </CommandItem>
                                <CommandItem>
                                    {Icon::new(IconName::Code)}
                                    "Code Editor"
                                </CommandItem>
                            </CommandGroup>
                        </CommandList>
                    </Command>
                </CommandDialog>
            </div>
        }
    }
}
