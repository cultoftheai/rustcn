use gpui::{Context, IntoElement, Render, SharedString, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct ButtonButtonGroup {
    open: bool,
    label: SharedString,
}

impl ButtonButtonGroup {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            open: false,
            label: "personal".into(),
        }
    }
}

impl Render for ButtonButtonGroup {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let label_view = cx.entity();
        markup! {
            <ButtonGroup>
                <ButtonGroup>
                    <Button variant={ButtonVariant::Outline} size={ButtonSize::Icon}>
                        {Icon::new(IconName::ArrowLeft)}
                    </Button>
                </ButtonGroup>
                <ButtonGroup>
                    <Button variant={ButtonVariant::Outline}>"Archive"</Button>
                    <Button variant={ButtonVariant::Outline}>"Report"</Button>
                </ButtonGroup>
                <ButtonGroup>
                    <Button variant={ButtonVariant::Outline}>"Snooze"</Button>
                    <DropdownMenu
                        open={self.open}
                        on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                            this.open = open;
                            cx.notify();
                        })}
                        trigger=<Button variant={ButtonVariant::Outline} size={ButtonSize::Icon} expanded={self.open}>
                            {Icon::new(IconName::Ellipsis)}
                        </Button>
                    >
                        <DropdownMenuContent align={DropdownMenuAlign::End} w={px(160.)}>
                            <DropdownMenuGroup>
                                <DropdownMenuItem>{Icon::new(IconName::MailCheck)} "Mark as Read"</DropdownMenuItem>
                                <DropdownMenuItem>{Icon::new(IconName::Archive)} "Archive"</DropdownMenuItem>
                            </DropdownMenuGroup>
                            <DropdownMenuSeparator />
                            <DropdownMenuGroup>
                                <DropdownMenuItem>{Icon::new(IconName::Clock)} "Snooze"</DropdownMenuItem>
                                <DropdownMenuItem>{Icon::new(IconName::CalendarPlus)} "Add to Calendar"</DropdownMenuItem>
                                <DropdownMenuItem>{Icon::new(IconName::ListFilter)} "Add to List"</DropdownMenuItem>
                                <DropdownMenuSub trigger=<DropdownMenuSubTrigger>{Icon::new(IconName::Tag)} "Label As..."</DropdownMenuSubTrigger>>
                                    <DropdownMenuRadioGroup
                                        value={self.label.clone()}
                                        on_change={move |label, _, cx| label_view.update(cx, |this, cx| {
                                            this.label = label;
                                            cx.notify();
                                        })}
                                    >
                                        <DropdownMenuRadioItem value="personal">"Personal"</DropdownMenuRadioItem>
                                        <DropdownMenuRadioItem value="work">"Work"</DropdownMenuRadioItem>
                                        <DropdownMenuRadioItem value="other">"Other"</DropdownMenuRadioItem>
                                    </DropdownMenuRadioGroup>
                                </DropdownMenuSub>
                            </DropdownMenuGroup>
                            <DropdownMenuSeparator />
                            <DropdownMenuGroup>
                                <DropdownMenuItem variant={DropdownMenuItemVariant::Destructive}>{Icon::new(IconName::Trash2)} "Trash"</DropdownMenuItem>
                            </DropdownMenuGroup>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </ButtonGroup>
            </ButtonGroup>
        }
    }
}
