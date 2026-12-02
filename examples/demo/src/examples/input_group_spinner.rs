use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn input_group_spinner() -> impl IntoElement {
    markup! {
        <div flex flex_col gap_4 w_full max_w={px(384.)}>
            <InputGroup>
                <InputGroupInput placeholder="Searching..." />
                <InputGroupAddon align={InputGroupAddonAlign::InlineEnd}>
                    <Spinner />
                </InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupInput placeholder="Processing..." />
                <InputGroupAddon>
                    <Spinner />
                </InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupInput placeholder="Saving changes..." />
                <InputGroupAddon align={InputGroupAddonAlign::InlineEnd}>
                    <InputGroupText>"Saving..."</InputGroupText>
                    <Spinner />
                </InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupInput placeholder="Refreshing data..." />
                <InputGroupAddon>
                    <Spinner icon={IconName::Loader} />
                </InputGroupAddon>
                <InputGroupAddon align={InputGroupAddonAlign::InlineEnd}>
                    <InputGroupText>"Please wait..."</InputGroupText>
                </InputGroupAddon>
            </InputGroup>
        </div>
    }
}
