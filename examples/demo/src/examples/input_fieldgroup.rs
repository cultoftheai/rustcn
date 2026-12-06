use gpui::{
    Context, Entity, FontWeight, IntoElement, Render, Window, div, prelude::*, px, relative,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct InputFieldgroup {
    name: Entity<InputState>,
    email: Entity<InputState>,
}

impl InputFieldgroup {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            name: cx.new(InputState::new),
            email: cx.new(InputState::new),
        }
    }
}

impl Render for InputFieldgroup {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (name, email) = (self.name.clone(), self.email.clone());
        markup! {
            <div flex flex_col gap_5 w_full max_w={px(320.)}>
                <div flex flex_col gap_2 w_full>
                    <div flex items_center gap_2 w_full text_size={cx.theme().text_sm} line_height={relative(1.375)} font_weight={FontWeight::MEDIUM}>
                        "Name"
                    </div>
                    <Input state={&self.name} placeholder="Jordan Lee" />
                </div>
                <div flex flex_col gap_2 w_full>
                    <div flex items_center gap_2 w_full text_size={cx.theme().text_sm} line_height={relative(1.375)} font_weight={FontWeight::MEDIUM}>
                        "Email"
                    </div>
                    <Input state={&self.email} placeholder="name@example.com" />
                    <div text_size={cx.theme().text_sm} line_height={px(21.)} text_color={cx.theme().muted_foreground}>
                        "We'll send updates to this address."
                    </div>
                </div>
                <div flex flex_row items_center gap_2 w_full>
                    <Button
                        variant={ButtonVariant::Outline}
                        on_click={move |_, _, cx| {
                            name.update(cx, |state, cx| state.set_text("", cx));
                            email.update(cx, |state, cx| state.set_text("", cx));
                        }}
                    >
                        "Reset"
                    </Button>
                    <Button>"Submit"</Button>
                </div>
            </div>
        }
    }
}
