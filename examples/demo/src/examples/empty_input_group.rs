use gpui::{App, IntoElement, div, prelude::*, relative};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn empty_input_group(cx: &App) -> impl IntoElement {
    markup! {
        <Empty>
            <EmptyHeader>
                <EmptyTitle>"404 - Not Found"</EmptyTitle>
                <EmptyDescription>
                    "The page you're looking for doesn't exist. Try searching for what you need below."
                </EmptyDescription>
            </EmptyHeader>
            <EmptyContent>
                <InputGroup w={relative(0.75)}>
                    <InputGroupInput placeholder="Try searching for pages..." />
                    <InputGroupAddon>{Icon::new(IconName::Search)}</InputGroupAddon>
                    <InputGroupAddon align={InputGroupAddonAlign::InlineEnd}>
                        <Kbd>"/"</Kbd>
                    </InputGroupAddon>
                </InputGroup>
                <EmptyDescription>
                    <div flex justify_center>
                        "Need help? "
                        <Link underline hover_text_color={cx.theme().primary}>"Contact support"</Link>
                    </div>
                </EmptyDescription>
            </EmptyContent>
        </Empty>
    }
}
