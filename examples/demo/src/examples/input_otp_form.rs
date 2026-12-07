use gpui::{
    App, FontWeight, HighlightStyle, IntoElement, StyledText, UnderlineStyle, div, prelude::*, px,
    relative,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn input_otp_form(cx: &App) -> impl IntoElement {
    let description = StyledText::new(
        "Enter the verification code we sent to your email address: m@example.com.",
    )
    .with_highlights([(
        59..72,
        HighlightStyle {
            font_weight: Some(FontWeight::MEDIUM),
            ..Default::default()
        },
    )]);
    let support =
        StyledText::new("Having trouble signing in? Contact support").with_highlights([(
            27..42,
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
    markup! {
        <Card w={px(346.)}>
            <CardHeader>
                <CardTitle>"Verify your login"</CardTitle>
                <CardDescription>{description}</CardDescription>
            </CardHeader>
            <CardContent>
                <div flex flex_col gap_2>
                    <div flex items_center justify_between>
                        <Label line_height={relative(1.375)}>"Verification code"</Label>
                        <Button variant={ButtonVariant::Outline} size={ButtonSize::ExtraSmall}>
                            {Icon::new(IconName::RefreshCw)}
                            "Resend Code"
                        </Button>
                    </div>
                    <InputOtp max_length={6}>
                        <InputOtpGroup>
                            <InputOtpSlot index={0} h={px(48.)} w={px(44.)} text_size={theme.text_xl} />
                            <InputOtpSlot index={1} h={px(48.)} w={px(44.)} text_size={theme.text_xl} />
                            <InputOtpSlot index={2} h={px(48.)} w={px(44.)} text_size={theme.text_xl} />
                        </InputOtpGroup>
                        <InputOtpSeparator mx_2 />
                        <InputOtpGroup>
                            <InputOtpSlot index={3} h={px(48.)} w={px(44.)} text_size={theme.text_xl} />
                            <InputOtpSlot index={4} h={px(48.)} w={px(44.)} text_size={theme.text_xl} />
                            <InputOtpSlot index={5} h={px(48.)} w={px(44.)} text_size={theme.text_xl} />
                        </InputOtpGroup>
                    </InputOtp>
                    <div text_size={theme.text_sm} line_height={px(21.)} text_color={theme.muted_foreground}>
                        <div underline>"I no longer have access to this email address."</div>
                    </div>
                </div>
            </CardContent>
            <CardFooter flex_col gap_2>
                <Button w_full>"Verify"</Button>
                <div w_full text_size={theme.text_sm} text_color={theme.muted_foreground}>
                    {support}
                </div>
            </CardFooter>
        </Card>
    }
}
