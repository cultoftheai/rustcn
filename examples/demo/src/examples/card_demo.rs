use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn card_demo() -> impl IntoElement {
    markup! {
        <Card w={px(384.)}>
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
    }
}
