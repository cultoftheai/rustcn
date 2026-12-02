use gpui::IntoElement;
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn input_otp_alphanumeric() -> impl IntoElement {
    markup! {
        <InputOtp max_length={6} pattern={InputOtpPattern::DigitsAndChars}>
            <InputOtpGroup>
                <InputOtpSlot index={0} />
                <InputOtpSlot index={1} />
                <InputOtpSlot index={2} />
            </InputOtpGroup>
            <InputOtpSeparator />
            <InputOtpGroup>
                <InputOtpSlot index={3} />
                <InputOtpSlot index={4} />
                <InputOtpSlot index={5} />
            </InputOtpGroup>
        </InputOtp>
    }
}
