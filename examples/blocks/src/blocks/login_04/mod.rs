//! shadcn `login-04`: a card split into a login form, with Apple, Google and Meta buttons, and a
//! cover image, above the terms.

mod linked_text;

use std::ops::Range;

use gpui::{
    App, Bounds, ClickEvent, Context, Entity, Focusable, FontWeight, IntoElement, Pixels, Render,
    Window, black, div, img, prelude::*, px, svg,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use linked_text::LinkedText;

/// The window width from which Tailwind's `md:` classes apply.
const MD: Pixels = px(768.);

const SIGN_UP: &str = "Don't have an account? Sign up";
const SIGN_UP_LINKS: &[Range<usize>] = std::slice::from_ref(&(23..30));
const TERMS: &str = "By clicking continue, you agree to our Terms of Service and Privacy Policy.";

const LOGOS: [&str; 3] = [
    "icons/brand/apple.svg",
    "icons/brand/google.svg",
    "icons/brand/meta.svg",
];

/// The login-04 block.
pub struct Login04 {
    email: Entity<InputState>,
    password: Entity<InputState>,
    sign_up: Entity<LinkedText>,
    terms: Entity<LinkedText>,
    image_ratio: f32,
}

impl Login04 {
    /// Creates the block.
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            email: cx.new(InputState::new),
            password: cx.new(InputState::new),
            sign_up: cx.new(|_| LinkedText::new(SIGN_UP, SIGN_UP_LINKS)),
            terms: cx.new(|_| LinkedText::new(TERMS, &[39..55, 60..74])),
            image_ratio: 1.,
        }
    }

    /// The form and, from `md:`, the image column beside it.
    fn content(&self, md: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <div
                grid
                grid_cols={if md { 2 } else { 1 }}
                on_children_prepainted={move |bounds, _, cx| {
                    view.update(cx, |this, cx| this.measure_image(&bounds, cx));
                }}
            >
                {self.form(md, cx)}
                if md {
                    {self.image(cx)}
                }
            </div>
        }
    }

    fn form(&self, md: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        markup! {
            <div p={if md { px(32.) } else { px(24.) }}>
                <FieldGroup>
                    {heading(theme)}
                    <Field>
                        <FieldLabel on_click={focus(&self.email)}>"Email"</FieldLabel>
                        <Input state={&self.email} placeholder="m@example.com" />
                    </Field>
                    <Field>
                        <div flex items_center>
                            <FieldLabel on_click={focus(&self.password)}>"Password"</FieldLabel>
                            <div
                                id="forgot-password"
                                ml_auto
                                text_size={theme.text_sm}
                                line_height={px(20.)}
                                cursor_pointer
                                hover={|style| style.underline()}
                            >
                                "Forgot your password?"
                            </div>
                        </div>
                        <Input state={&self.password} input_type={InputType::Password} />
                    </Field>
                    <Field>
                        <Button>"Login"</Button>
                    </Field>
                    <FieldSeparator content_background={theme.card}>"Or continue with"</FieldSeparator>
                    <Field grid grid_cols={3} gap_4>
                        for (ix, logo) in LOGOS.into_iter().enumerate() {
                            <Button id={("social", ix)} variant={ButtonVariant::Outline}>
                                {brand_logo(logo, theme)}
                            </Button>
                        }
                    </Field>
                    <FieldDescription text_center>{self.sign_up.clone()}</FieldDescription>
                </FieldGroup>
            </div>
        }
    }

    /// The placeholder image, cut to the column so it keeps the rounded corners of the card. In
    /// dark mode it is gray and dimmed to 20% (`dark:brightness-[0.2] dark:grayscale`).
    fn image(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let dark = theme.mode() == ThemeMode::Dark;
        markup! {
            <div relative bg={theme.muted} rounded_r={theme.radius_xl}>
                {img(cover_image("images/placeholder.svg", self.image_ratio))
                    .absolute()
                    .inset_0()
                    .size_full()
                    .rounded_r(theme.radius_xl)
                    .grayscale(dark)}
                if dark {
                    <div absolute inset_0 rounded_r={theme.radius_xl} bg={black().opacity(0.8)} />
                }
            </div>
        }
    }

    /// Keeps the width / height ratio of the image column, the second of `bounds`.
    fn measure_image(&mut self, bounds: &[Bounds<Pixels>], cx: &mut Context<Self>) {
        let Some(column) = bounds.get(1) else {
            return;
        };
        let ratio = column.size.width / column.size.height;
        if (ratio - self.image_ratio).abs() > 0.001 {
            self.image_ratio = ratio;
            cx.notify();
        }
    }
}

impl Render for Login04 {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let md = window.viewport_size().width >= MD;
        let theme = cx.theme();
        markup! {
            <div
                size_full
                flex
                flex_col
                items_center
                justify_center
                bg={theme.muted}
                p={if md { px(40.) } else { px(24.) }}
            >
                <div w_full max_w={if md { px(896.) } else { px(384.) }} flex flex_col gap_6>
                    <Card p_0>
                        <CardContent p_0>{self.content(md, cx)}</CardContent>
                    </Card>
                    <FieldDescription px_6 text_center>{self.terms.clone()}</FieldDescription>
                </div>
            </div>
        }
    }
}

/// The title and the muted subtitle, centered.
fn heading(theme: &Theme) -> impl IntoElement {
    markup! {
        <div flex flex_col items_center gap_2 text_center>
            <div text_size={theme.text_2xl} line_height={px(32.)} font_weight={FontWeight::BOLD}>
                "Welcome back"
            </div>
            <div text_color={theme.muted_foreground}>"Login to your Acme Inc account"</div>
        </div>
    }
}

/// A 16px brand logo in the text color of an outline button.
fn brand_logo(path: &'static str, theme: &Theme) -> impl IntoElement {
    svg().path(path).size_4().text_color(theme.foreground)
}

/// Focuses `input` when its label is clicked, like `htmlFor`.
fn focus(input: &Entity<InputState>) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let input = input.clone();
    move |_, window, cx| window.focus(&input.focus_handle(cx))
}
