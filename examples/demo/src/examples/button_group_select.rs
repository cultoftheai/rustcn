use gpui::{Context, IntoElement, Render, SharedString, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct ButtonGroupSelect {
    currency: Option<SharedString>,
}

impl ButtonGroupSelect {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            currency: Some("$".into()),
        }
    }
}

impl Render for ButtonGroupSelect {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <ButtonGroup>
                <ButtonGroup>
                    <Select
                        value={self.currency.clone()}
                        on_change={move |currency, _, cx| view.update(cx, |this, cx| {
                            this.currency = currency;
                            cx.notify();
                        })}
                        trigger=<SelectTrigger font_family={cx.theme().font_mono.clone()} />
                    >
                        <SelectContent align_item_with_trigger={false}>
                            <SelectGroup>
                                <SelectItem value="$">"$"</SelectItem>
                                <SelectItem value="€">"€"</SelectItem>
                                <SelectItem value="£">"£"</SelectItem>
                            </SelectGroup>
                        </SelectContent>
                    </Select>
                    <Input placeholder="10.00" w={px(191.)} />
                </ButtonGroup>
                <ButtonGroup>
                    <Button variant={ButtonVariant::Outline} size={ButtonSize::Icon}>
                        {Icon::new(IconName::ArrowRight)}
                    </Button>
                </ButtonGroup>
            </ButtonGroup>
        }
    }
}
