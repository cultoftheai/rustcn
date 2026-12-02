use gpui::{Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const OPTIONS: [(&str, &str, f32); 4] = [
    ("4", "16px", 16.),
    ("5", "20px", 20.),
    ("6", "24px", 24.),
    ("8", "32px", 32.),
];

pub struct CardSpacing {
    spacing: SharedString,
}

impl CardSpacing {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            spacing: "4".into(),
        }
    }
}

impl Render for CardSpacing {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let spacing = OPTIONS
            .iter()
            .find(|(value, _, _)| *value == self.spacing.as_ref())
            .map_or(16., |(_, _, pixels)| *pixels);
        markup! {
            <div flex flex_col gap_4 w={px(384.)}>
                <ToggleGroup
                    w_full
                    justify_center
                    variant={ToggleVariant::Outline}
                    size={ToggleSize::Small}
                    value={[self.spacing.clone()]}
                    on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                        if let Some(spacing) = value.first() {
                            this.spacing = spacing.clone();
                            cx.notify();
                        }
                    })}
                >
                    for (value, label, _) in OPTIONS {
                        <ToggleGroupItem value={value}>{label}</ToggleGroupItem>
                    }
                </ToggleGroup>
                <Card w_full spacing={px(spacing)}>
                    <CardHeader>
                        <CardTitle>"Login to your account"</CardTitle>
                        <CardDescription>"Enter your email below to login to your account"</CardDescription>
                        <CardAction>
                            <Button variant={ButtonVariant::Link}>"Sign Up"</Button>
                        </CardAction>
                    </CardHeader>
                    <CardContent>
                        <div flex flex_col gap_6>
                            <div flex flex_col gap_2>
                                <Label>"Email"</Label>
                                <Input placeholder="m@example.com" />
                            </div>
                            <div flex flex_col gap_2>
                                <div flex items_center>
                                    <Label>"Password"</Label>
                                    <div id="forgot-password" ml_auto text_sm cursor_pointer hover={|style| style.underline()}>
                                        "Forgot your password?"
                                    </div>
                                </div>
                                <Input input_type={InputType::Password} />
                            </div>
                        </div>
                    </CardContent>
                    <CardFooter flex_col gap_2>
                        <Button w_full>"Login"</Button>
                        <Button variant={ButtonVariant::Outline} w_full>"Login with Google"</Button>
                    </CardFooter>
                </Card>
            </div>
        }
    }
}
