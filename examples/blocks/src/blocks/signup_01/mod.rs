//! shadcn `signup-01`: a card with a sign up form of name, email, password and confirmation.

mod linked_text;

use std::ops::Range;

use gpui::{
    App, ClickEvent, Context, Entity, Focusable, IntoElement, Pixels, Render, Window, div,
    prelude::*, px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use linked_text::LinkedText;

/// The window width from which Tailwind's `md:` classes apply.
const MD: Pixels = px(768.);

const SIGN_IN: &str = "Already have an account? Sign in";
const SIGN_IN_LINKS: &[Range<usize>] = std::slice::from_ref(&(25..32));

/// The signup-01 block.
pub struct Signup01 {
    name: Entity<InputState>,
    email: Entity<InputState>,
    password: Entity<InputState>,
    confirm_password: Entity<InputState>,
    sign_in: Entity<LinkedText>,
}

impl Signup01 {
    /// Creates the block.
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            name: cx.new(InputState::new),
            email: cx.new(InputState::new),
            password: cx.new(InputState::new),
            confirm_password: cx.new(InputState::new),
            sign_in: cx.new(|_| LinkedText::new(SIGN_IN, SIGN_IN_LINKS)),
        }
    }

    fn form(&self) -> impl IntoElement {
        markup! {
            <FieldGroup>
                <Field>
                    <FieldLabel on_click={focus(&self.name)}>"Full Name"</FieldLabel>
                    <Input state={&self.name} placeholder="John Doe" />
                </Field>
                <Field>
                    <FieldLabel on_click={focus(&self.email)}>"Email"</FieldLabel>
                    <Input state={&self.email} placeholder="m@example.com" />
                    <FieldDescription>
                        "We'll use this to contact you. We will not share your email with anyone else."
                    </FieldDescription>
                </Field>
                <Field>
                    <FieldLabel on_click={focus(&self.password)}>"Password"</FieldLabel>
                    <Input state={&self.password} input_type={InputType::Password} />
                    <FieldDescription>"Must be at least 8 characters long."</FieldDescription>
                </Field>
                <Field>
                    <FieldLabel on_click={focus(&self.confirm_password)}>"Confirm Password"</FieldLabel>
                    <Input state={&self.confirm_password} input_type={InputType::Password} />
                    <FieldDescription>"Please confirm your password."</FieldDescription>
                </Field>
                <FieldGroup>
                    <Field>
                        <Button>"Create Account"</Button>
                        <Button variant={ButtonVariant::Outline}>"Sign up with Google"</Button>
                        <FieldDescription px_6 text_center>{self.sign_in.clone()}</FieldDescription>
                    </Field>
                </FieldGroup>
            </FieldGroup>
        }
    }
}

impl Render for Signup01 {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let md = window.viewport_size().width >= MD;
        markup! {
            <div size_full flex items_center justify_center p={if md { px(40.) } else { px(24.) }}>
                <div w_full max_w={px(384.)}>
                    <Card>
                        <CardHeader>
                            <CardTitle>"Create an account"</CardTitle>
                            <CardDescription>
                                "Enter your information below to create your account"
                            </CardDescription>
                        </CardHeader>
                        <CardContent>{self.form()}</CardContent>
                    </Card>
                </div>
            </div>
        }
    }
}

/// Focuses `input` when its label is clicked, like `htmlFor`.
fn focus(input: &Entity<InputState>) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let input = input.clone();
    move |_, window, cx| window.focus(&input.focus_handle(cx))
}
