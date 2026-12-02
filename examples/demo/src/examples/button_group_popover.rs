use gpui::{Context, IntoElement, Render, Window, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct ButtonGroupPopover {
    open: bool,
}

impl ButtonGroupPopover {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for ButtonGroupPopover {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <ButtonGroup>
                <Button variant={ButtonVariant::Outline}>
                    {Icon::new(IconName::Bot)}
                    "Copilot"
                </Button>
                <Popover
                    open={self.open}
                    on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                        this.open = open;
                        cx.notify();
                    })}
                    trigger=<Button variant={ButtonVariant::Outline} size={ButtonSize::Icon} expanded={self.open}>
                        {Icon::new(IconName::ChevronDown)}
                    </Button>
                >
                    <PopoverContent align={PopoverAlign::End} rounded={cx.theme().radius_xl}>
                        <PopoverHeader>
                            <PopoverTitle>"Start a new task with Copilot"</PopoverTitle>
                            <PopoverDescription>"Describe your task in natural language."</PopoverDescription>
                        </PopoverHeader>
                        <div flex flex_col gap_2 w_full>
                            <Textarea placeholder="I need to..." />
                            <div text_size={cx.theme().text_sm} text_color={cx.theme().muted_foreground}>
                                "Copilot will open a pull request for review."
                            </div>
                        </div>
                    </PopoverContent>
                </Popover>
            </ButtonGroup>
        }
    }
}
