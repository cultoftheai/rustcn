use gpui::IntoElement;
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn input_otp_separator() -> impl IntoElement {
    markup! {
        <InputOtp max_length={6}>
            <InputOtpGroup>
                <InputOtpSlot index={0} />
                <InputOtpSlot index={1} />
            </InputOtpGroup>
            <InputOtpSeparator />
            <InputOtpGroup>
                <InputOtpSlot index={2} />
                <InputOtpSlot index={3} />
            </InputOtpGroup>
            <InputOtpSeparator />
            <InputOtpGroup>
                <InputOtpSlot index={4} />
                <InputOtpSlot index={5} />
            </InputOtpGroup>
        </InputOtp>
    }
}
