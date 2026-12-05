//! shadcn `login-05`: an email-only login form under a logo, with Apple and Google buttons,
//! above the terms.

mod linked_text;

use std::ops::Range;

use gpui::{
    App, ClickEvent, Context, Entity, Focusable, FontWeight, IntoElement, Pixels, Render, Window,
    div, prelude::*, px, svg,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use linked_text::LinkedText;

/// The window width from which Tailwind's `sm:` classes apply.
const SM: Pixels = px(640.);
/// The window width from which Tailwind's `md:` classes apply.
const MD: Pixels = px(768.);

const SIGN_UP: &str = "Don't have an account? Sign up";
const SIGN_UP_LINKS: &[Range<usize>] = std::slice::from_ref(&(23..30));
const TERMS: &str = "By clicking continue, you agree to our Terms of Service and Privacy Policy.";

const PROVIDERS: [(&str, &str); 2] = [
    ("icons/brand/apple.svg", "Continue with Apple"),
    ("icons/brand/google.svg", "Continue with Google"),
];

/// The login-05 block.
pub struct Login05 {
    email: Entity<InputState>,
    sign_up: Entity<LinkedText>,
    terms: Entity<LinkedText>,
}

impl Login05 {
    /// Creates the block.
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            email: cx.new(InputState::new),
            sign_up: cx.new(|_| LinkedText::new(SIGN_UP, SIGN_UP_LINKS)),
            terms: cx.new(|_| LinkedText::new(TERMS, &[39..55, 60..74])),
        }
    }

    fn form(&self, sm: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        markup! {
            <FieldGroup>
                {self.heading(theme)}
                <Field>
                    <FieldLabel on_click={focus(&self.email)}>"Email"</FieldLabel>
                    <Input state={&self.email} placeholder="m@example.com" />
                </Field>
                <Field>
                    <Button>"Login"</Button>
                </Field>
                <FieldSeparator>"Or"</FieldSeparator>
                <Field grid grid_cols={if sm { 2 } else { 1 }} gap_4>
                    for (ix, (logo, label)) in PROVIDERS.into_iter().enumerate() {
                        <Button id={("provider", ix)} variant={ButtonVariant::Outline}>
                            {svg().path(logo).size_4().text_color(theme.foreground)}
                            {label}
                        </Button>
                    }
                </Field>
            </FieldGroup>
        }
    }

    /// The logo, the title and the sign up link, centered.
    fn heading(&self, theme: &Theme) -> impl IntoElement {
        markup! {
            <div flex flex_col items_center gap_2 text_center>
                <div flex size_8 items_center justify_center rounded={theme.radius_md}>
                    {Icon::new(IconName::GalleryVerticalEnd).size_6()}
                </div>
                <div text_size={theme.text_xl} line_height={px(28.)} font_weight={FontWeight::BOLD}>
                    "Welcome to Acme Inc."
                </div>
                <FieldDescription w_full text_center>{self.sign_up.clone()}</FieldDescription>
            </div>
        }
    }
}

impl Render for Login05 {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let width = window.viewport_size().width;
        let padding = if width >= MD { px(40.) } else { px(24.) };
        let column = (width - padding * 2.).min(px(384.));
        let theme = cx.theme();
        markup! {
            <div
                size_full
                flex
                flex_col
                items_center
                justify_center
                gap_6
                bg={theme.background}
                p={padding}
            >
                <div w={column} flex flex_col gap_6>
                    {self.form(width >= SM, cx)}
                    <FieldDescription px_6 text_center>{self.terms.clone()}</FieldDescription>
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
