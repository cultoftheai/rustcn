use gpui::{Context, IntoElement, Render, Window, prelude::*, px, rgb};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct ButtonGroupInputGroup {
    voice: bool,
}

impl ButtonGroupInputGroup {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { voice: false }
    }
}

impl Render for ButtonGroupInputGroup {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let voice_button = InputGroupButton::new()
            .size(InputGroupButtonSize::IconExtraSmall)
            .rounded_full()
            .on_click(cx.listener(|this, _, _, cx| {
                this.voice = !this.voice;
                cx.notify();
            }))
            .child(Icon::new(IconName::AudioLines));
        let voice_button = match (self.voice, cx.theme().mode()) {
            (false, _) => voice_button,
            (true, ThemeMode::Light) => voice_button.bg(rgb(0xffedd4)).text_color(rgb(0xca3500)),
            (true, ThemeMode::Dark) => voice_button.bg(rgb(0x9f2d00)).text_color(rgb(0xffedd4)),
        };
        let placeholder = if self.voice {
            "Record and send audio..."
        } else {
            "Send a message..."
        };
        markup! {
            <ButtonGroup>
                <ButtonGroup>
                    <Button variant={ButtonVariant::Outline} size={ButtonSize::Icon} rounded_full>
                        {Icon::new(IconName::Plus)}
                    </Button>
                </ButtonGroup>
                <ButtonGroup>
                    <InputGroup rounded_full w={px(214.)}>
                        <InputGroupInput placeholder={placeholder} disabled={self.voice} />
                        <InputGroupAddon align={InputGroupAddonAlign::InlineEnd}>
                            <Tooltip trigger={voice_button}>"Voice Mode"</Tooltip>
                        </InputGroupAddon>
                    </InputGroup>
                </ButtonGroup>
            </ButtonGroup>
        }
    }
}
