//! shadcn `login-01`: a login form in a card, centered in the window.

use gpui::{Context, Entity, Focusable, IntoElement, Pixels, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

/// The login-01 block.
pub struct Login01 {
    email: Entity<InputState>,
    password: Entity<InputState>,
}

impl Login01 {
    /// Creates the block with empty inputs.
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            email: cx.new(InputState::new),
            password: cx.new(InputState::new),
        }
    }

    fn form(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let email = self.email.clone();
        let password = self.password.clone();
        markup! {
            <FieldGroup>
                <Field>
                    <FieldLabel on_click={move |_, window, cx| window.focus(&email.focus_handle(cx))}>
                        "Email"
                    </FieldLabel>
                    <Input state={&self.email} placeholder="m@example.com" />
                </Field>
                <Field>
                    <div flex items_center>
                        <FieldLabel on_click={move |_, window, cx| window.focus(&password.focus_handle(cx))}>
                            "Password"
                        </FieldLabel>
                        <div id="forgot-password" ml_auto cursor_pointer hover={|style| style.underline()}>
                            "Forgot your password?"
                        </div>
                    </div>
                    <Input state={&self.password} input_type={InputType::Password} />
                </Field>
                <Field>
                    <Button>"Login"</Button>
                    <Button variant={ButtonVariant::Outline}>"Login with Google"</Button>
                    {sign_up(cx)}
                </Field>
            </FieldGroup>
        }
    }
}

impl Render for Login01 {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        markup! {
            <div size_full flex items_center justify_center p={page_padding(window)}>
                <Card w_full max_w={px(384.)}>
                    <CardHeader>
                        <CardTitle>"Login to your account"</CardTitle>
                        <CardDescription>"Enter your email below to login to your account"</CardDescription>
                    </CardHeader>
                    <CardContent>{self.form(cx)}</CardContent>
                </Card>
            </div>
        }
    }
}

/// shadcn `p-6 md:p-10`.
fn page_padding(window: &Window) -> Pixels {
    if window.viewport_size().width >= px(768.) {
        px(40.)
    } else {
        px(24.)
    }
}

/// "Don't have an account? Sign up", with an underlined link that turns primary on hover.
fn sign_up(cx: &Context<Login01>) -> impl IntoElement {
    let primary = cx.theme().primary;
    markup! {
        <FieldDescription flex justify_center>
            "Don't have an account? "
            <div id="sign-up" underline cursor_pointer hover={move |style| style.underline().text_color(primary)}>
                "Sign up"
            </div>
        </FieldDescription>
    }
}
