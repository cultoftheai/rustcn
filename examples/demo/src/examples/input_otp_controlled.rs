use gpui::{Context, Entity, IntoElement, Render, Window, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct InputOtpControlled {
    otp: Entity<InputOtpState>,
}

impl InputOtpControlled {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        let otp = cx.new(InputOtpState::new);
        cx.subscribe(&otp, |_, _, _: &InputOtpEvent, cx| cx.notify())
            .detach();
        Self { otp }
    }
}

impl Render for InputOtpControlled {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let value = self.otp.read(cx).value();
        markup! {
            <div flex flex_col gap_2>
                <InputOtp state={&self.otp} max_length={6}>
                    <InputOtpGroup>
                        <InputOtpSlot index={0} />
                        <InputOtpSlot index={1} />
                        <InputOtpSlot index={2} />
                        <InputOtpSlot index={3} />
                        <InputOtpSlot index={4} />
                        <InputOtpSlot index={5} />
                    </InputOtpGroup>
                </InputOtp>
                <div text_center text_size={cx.theme().text_sm}>
                    if value.is_empty() {
                        "Enter your one-time password."
                    } else {
                        {format!("You entered: {value}")}
                    }
                </div>
            </div>
        }
    }
}
