//! shadcn `login-02`: a login form under a logo on the left, a cover image on the right.

use gpui::{
    Context, Entity, Focusable, FontWeight, IntoElement, Pixels, Render, Window, black, div, img,
    prelude::*, px, svg,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

/// The login-02 block.
pub struct Login02 {
    email: Entity<InputState>,
    password: Entity<InputState>,
}

impl Login02 {
    /// Creates the block with empty inputs.
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            email: cx.new(InputState::new),
            password: cx.new(InputState::new),
        }
    }

    /// The left column: the logo at the top and the form in the middle.
    fn form_column(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let wide = window.viewport_size().width >= px(768.);
        markup! {
            <div flex flex_col gap_4 p={if wide { px(40.) } else { px(24.) }}>
                {div().flex().gap_2().when(!wide, |row| row.justify_center()).child(logo(cx))}
                <div flex flex_1 items_center justify_center>
                    <div w_full max_w={px(320.)}>{self.form(cx)}</div>
                </div>
            </div>
        }
    }

    fn form(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let email = self.email.clone();
        let password = self.password.clone();
        let theme = cx.theme();
        markup! {
            <FieldGroup>
                <div flex flex_col gap_1 text_center>
                    <div text_size={theme.text_2xl} line_height={px(32.)} font_weight={FontWeight::BOLD}>
                        "Login to your account"
                    </div>
                    <div text_size={theme.text_sm} line_height={px(20.)} text_color={theme.muted_foreground}>
                        "Enter your email below to login to your account"
                    </div>
                </div>
                <Field>
                    <FieldLabel on_click={move |_, window, cx| window.focus(&email.focus_handle(cx))}>
                        "Email"
                    </FieldLabel>
                    <Input state={&self.email} placeholder="m@example.com" />
                </Field>
                <Field>
                    <div flex items_center text_size={theme.text_sm} line_height={px(20.)}>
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
                </Field>
                <FieldSeparator>"Or continue with"</FieldSeparator>
                <Field>
                    <Button variant={ButtonVariant::Outline}>
                        {svg().path("icons/brand/github.svg").size_4().text_color(theme.foreground)}
                        "Login with GitHub"
                    </Button>
                    {sign_up(cx)}
                </Field>
            </FieldGroup>
        }
    }
}

impl Render for Login02 {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = window.viewport_size();
        let wide = viewport.width >= px(1024.);
        markup! {
            <div size_full grid grid_cols={if wide { 2 } else { 1 }}>
                {self.form_column(window, cx)}
                if wide {
                    {cover(viewport.width / 2., viewport.height, cx)}
                }
            </div>
        }
    }
}

/// The "Acme Inc." logo: an icon in a small primary box and the name.
fn logo(cx: &Context<Login02>) -> impl IntoElement {
    let theme = cx.theme();
    markup! {
        <div flex items_center gap_2 text_size={theme.text_base} line_height={px(24.)} font_weight={FontWeight::MEDIUM}>
            <div flex size_6 items_center justify_center rounded={theme.radius_md} bg={theme.primary} text_color={theme.primary_foreground}>
                {Icon::new(IconName::GalleryVerticalEnd)}
            </div>
            "Acme Inc."
        </div>
    }
}

/// "Don't have an account? Sign up", with an underlined link that turns primary on hover.
fn sign_up(cx: &Context<Login02>) -> impl IntoElement {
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

/// The right column: the placeholder image covering a `width` x `height` box, darkened and
/// grey in dark mode (shadcn `dark:brightness-[0.2] dark:grayscale`).
fn cover(width: Pixels, height: Pixels, cx: &Context<Login02>) -> impl IntoElement {
    let theme = cx.theme();
    let dark = theme.mode() == ThemeMode::Dark;
    markup! {
        <div relative bg={theme.muted}>
            {img(cover_image("images/placeholder.svg", width / height)).absolute().inset_0().size_full().grayscale(dark)}
            if dark {
                <div absolute inset_0 bg={black().opacity(0.8)} />
            }
        </div>
    }
}
