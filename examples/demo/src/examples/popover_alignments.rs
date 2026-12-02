use gpui::{App, Context, Entity, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct PopoverAlignments {
    open: [bool; 3],
}

impl PopoverAlignments {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: [false; 3] }
    }

    fn set_open(view: &Entity<Self>, ix: usize) -> impl Fn(bool, &mut Window, &mut App) + 'static {
        let view = view.clone();
        move |open, _, cx| {
            view.update(cx, |this, cx| {
                this.open[ix] = open;
                cx.notify();
            })
        }
    }
}

impl Render for PopoverAlignments {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let alignments = [
            (PopoverAlign::Start, "Start", "Aligned to start"),
            (PopoverAlign::Center, "Center", "Aligned to center"),
            (PopoverAlign::End, "End", "Aligned to end"),
        ];
        markup! {
            <div flex gap_6>
                for (ix, (align, label, text)) in alignments.into_iter().enumerate() {
                    <Popover
                        id={("popover", ix)}
                        open={self.open[ix]}
                        on_open_change={Self::set_open(&view, ix)}
                        trigger=<Button
                            id={("align", ix)}
                            variant={ButtonVariant::Outline}
                            size={ButtonSize::Small}
                            expanded={self.open[ix]}
                        >
                            {label}
                        </Button>
                    >
                        <PopoverContent align={align} w={px(160.)}>{text}</PopoverContent>
                    </Popover>
                }
            </div>
        }
    }
}
