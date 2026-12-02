use gpui::{Context, Entity, IntoElement, Render, Window, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct InputOtpInvalid {
    otp: Entity<InputOtpState>,
}

impl InputOtpInvalid {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        let otp = cx.new(|cx| {
            let mut otp = InputOtpState::new(cx);
            otp.set_value("000000", cx);
            otp
        });
        Self { otp }
    }
}

impl Render for InputOtpInvalid {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        markup! {
            <InputOtp state={&self.otp} max_length={6}>
                <InputOtpGroup>
                    <InputOtpSlot index={0} invalid=true />
                    <InputOtpSlot index={1} invalid=true />
                </InputOtpGroup>
                <InputOtpSeparator />
                <InputOtpGroup>
                    <InputOtpSlot index={2} invalid=true />
                    <InputOtpSlot index={3} invalid=true />
                </InputOtpGroup>
                <InputOtpSeparator />
                <InputOtpGroup>
                    <InputOtpSlot index={4} invalid=true />
                    <InputOtpSlot index={5} invalid=true />
                </InputOtpGroup>
            </InputOtp>
        }
    }
}
