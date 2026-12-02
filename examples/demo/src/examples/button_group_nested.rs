use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn button_group_nested() -> impl IntoElement {
    markup! {
        <ButtonGroup>
            <ButtonGroup>
                <Button variant={ButtonVariant::Outline} size={ButtonSize::Icon}>
                    {Icon::new(IconName::Plus)}
                </Button>
            </ButtonGroup>
            <ButtonGroup>
                <InputGroup w={px(211.)}>
                    <InputGroupInput placeholder="Send a message..." />
                    <InputGroupAddon align={InputGroupAddonAlign::InlineEnd}>
                        <Tooltip trigger={Icon::new(IconName::AudioLines)}>"Voice Mode"</Tooltip>
                    </InputGroupAddon>
                </InputGroup>
            </ButtonGroup>
        </ButtonGroup>
    }
}
