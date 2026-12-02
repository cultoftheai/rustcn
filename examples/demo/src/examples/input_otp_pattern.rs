use gpui::{IntoElement, div, prelude::*, relative};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn input_otp_pattern() -> impl IntoElement {
    markup! {
        <div flex flex_col gap_2>
            <Label line_height={relative(1.375)}>"Digits Only"</Label>
            <InputOtp max_length={6} pattern={InputOtpPattern::Digits}>
                <InputOtpGroup>
                    <InputOtpSlot index={0} />
                    <InputOtpSlot index={1} />
                    <InputOtpSlot index={2} />
                    <InputOtpSlot index={3} />
                    <InputOtpSlot index={4} />
                    <InputOtpSlot index={5} />
                </InputOtpGroup>
            </InputOtp>
        </div>
    }
}
