use gpui::{
    Context, HighlightStyle, IntoElement, Render, StyledText, UnderlineStyle, Window, div,
    prelude::*, px, svg,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct AlertDialogDestructive {
    open: bool,
}

impl AlertDialogDestructive {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for AlertDialogDestructive {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let text = "This will permanently delete this chat conversation. View Settings delete any memories saved during this chat.";
        let styled_description = StyledText::new(text).with_highlights([(
            58..66,
            HighlightStyle {
                underline: Some(UnderlineStyle {
                    thickness: px(1.),
                    color: None,
                    wavy: false,
                }),
                ..Default::default()
            },
        )]);
        let theme = cx.theme();
        let media_bg = match theme.mode() {
            ThemeMode::Light => theme.destructive.opacity(0.1),
            ThemeMode::Dark => theme.destructive.opacity(0.2),
        };
        let view = cx.entity();
        markup! {
            <div>
                <Button
                    variant={ButtonVariant::Destructive}
                    on:click={cx.listener(|this, _, _, cx| {
                        this.open = true;
                        cx.notify();
                    })}
                >
                    "Delete Chat"
                </Button>
                <AlertDialog
                    open={self.open}
                    size={AlertDialogSize::Small}
                    media=<AlertDialogMedia bg={media_bg}>
                        {svg().path("icons/trash-2.svg").size_6().text_color(theme.destructive)}
                    </AlertDialogMedia>
                    title="Delete chat?"
                    description={styled_description}
                    cancel="Cancel"
                    action=<Button variant={ButtonVariant::Destructive}>"Delete"</Button>
                    on_close={move |_, cx| {
                        view.update(cx, |this, cx| {
                            this.open = false;
                            cx.notify();
                        })
                    }}
                />
            </div>
        }
    }
}
