use gpui::IntoElement;
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn input_otp_four_digits() -> impl IntoElement {
    markup! {
        <InputOtp max_length={4} pattern={InputOtpPattern::Digits}>
            <InputOtpGroup>
                <InputOtpSlot index={0} />
                <InputOtpSlot index={1} />
                <InputOtpSlot index={2} />
                <InputOtpSlot index={3} />
            </InputOtpGroup>
        </InputOtp>
    }
}
