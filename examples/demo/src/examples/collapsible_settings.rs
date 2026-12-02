use gpui::{Context, Entity, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct CollapsibleSettings {
    open: bool,
    inputs: [Entity<InputState>; 4],
}

impl CollapsibleSettings {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            open: false,
            inputs: [input(cx), input(cx), input(cx), input(cx)],
        }
    }
}

fn input(cx: &mut Context<CollapsibleSettings>) -> Entity<InputState> {
    cx.new(|cx| {
        let mut state = InputState::new(cx);
        state.set_text("0", cx);
        state
    })
}

impl Render for CollapsibleSettings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let icon = if self.open {
            IconName::Minimize
        } else {
            IconName::Maximize
        };
        markup! {
            <Card size={CardSize::Small} w={px(320.)}>
                <CardHeader>
                    <CardTitle>"Radius"</CardTitle>
                    <CardDescription>"Set the corner radius of the element."</CardDescription>
                </CardHeader>
                <CardContent>
                    <Collapsible flex items_start gap_2>
                        <div flex flex_col gap_2 w_full>
                            <div flex gap_2>
                                <div flex_1 min_w_0><Input state={&self.inputs[0]} placeholder="0" /></div>
                                <div flex_1 min_w_0><Input state={&self.inputs[1]} placeholder="0" /></div>
                            </div>
                            <CollapsibleContent open={self.open} flex gap_2>
                                <div flex_1 min_w_0><Input state={&self.inputs[2]} placeholder="0" /></div>
                                <div flex_1 min_w_0><Input state={&self.inputs[3]} placeholder="0" /></div>
                            </CollapsibleContent>
                        </div>
                        <CollapsibleTrigger
                            open={self.open}
                            on_open_change={move |open, _, cx| entity.update(cx, |this, cx| {
                                this.open = open;
                                cx.notify();
                            })}
                        >
                            <Button
                                variant={ButtonVariant::Outline}
                                size={ButtonSize::Icon}
                                expanded={self.open}
                            >
                                {Icon::new(icon)}
                            </Button>
                        </CollapsibleTrigger>
                    </Collapsible>
                </CardContent>
            </Card>
        }
    }
}
