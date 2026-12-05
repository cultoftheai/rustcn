//! shadcn `login-03`: a logo, a login card with Apple and Google buttons, and the terms, on a
//! muted page.

use std::ops::Range;

use gpui::{
    Context, Entity, Focusable, FontWeight, HighlightStyle, Hsla, InteractiveText, IntoElement,
    Pixels, Render, StyledText, UnderlineStyle, Window, div, prelude::*, px, svg,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const TERMS: &str = "By clicking continue, you agree to our Terms of Service and Privacy Policy.";

/// The links of [`TERMS`]: "Terms of Service" and "Privacy Policy".
const TERMS_LINKS: [Range<usize>; 2] = [39..55, 60..74];

/// The login-03 block.
pub struct Login03 {
    email: Entity<InputState>,
    password: Entity<InputState>,
    hovered_term: Option<usize>,
}

impl Login03 {
    /// Creates the block with empty inputs.
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            email: cx.new(InputState::new),
            password: cx.new(InputState::new),
            hovered_term: None,
        }
    }

    fn card(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        markup! {
            <Card>
                <CardHeader text_center>
                    <CardTitle text_size={theme.text_xl} line_height={px(27.5)} font_weight={FontWeight::MEDIUM}>
                        "Welcome back"
                    </CardTitle>
                    <CardDescription>"Login with your Apple or Google account"</CardDescription>
                </CardHeader>
                <CardContent>{self.form(cx)}</CardContent>
            </Card>
        }
    }

    fn form(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let email = self.email.clone();
        let password = self.password.clone();
        let theme = cx.theme();
        markup! {
            <FieldGroup>
                <Field>
                    <Button variant={ButtonVariant::Outline}>
                        {brand_logo("icons/brand/apple.svg", theme)}
                        "Login with Apple"
                    </Button>
                    <Button variant={ButtonVariant::Outline}>
                        {brand_logo("icons/brand/google.svg", theme)}
                        "Login with Google"
                    </Button>
                </Field>
                <FieldSeparator content_background={theme.card}>"Or continue with"</FieldSeparator>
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
                    {sign_up(theme.primary)}
                </Field>
            </FieldGroup>
        }
    }

    /// The terms under the card. Their links are underlined and turn primary on hover.
    fn terms(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let text = StyledText::new(TERMS)
            .with_highlights(link_highlights(self.hovered_term, cx.theme().primary));
        let terms = InteractiveText::new("terms", text)
            .on_click(TERMS_LINKS.to_vec(), |_, _, _| {})
            .on_hover(move |index, _, _, cx| {
                view.update(cx, |this, cx| this.hover_term(index, cx))
            });
        markup! {
            <FieldDescription px_6>
                <div text_center>{terms}</div>
            </FieldDescription>
        }
    }

    /// Remembers which link of the terms holds the character under the pointer.
    fn hover_term(&mut self, index: Option<usize>, cx: &mut Context<Self>) {
        let hovered = index.and_then(|ix| TERMS_LINKS.iter().position(|link| link.contains(&ix)));
        if hovered != self.hovered_term {
            self.hovered_term = hovered;
            cx.notify();
        }
    }
}

impl Render for Login03 {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let padding = page_padding(window);
        let width = (window.viewport_size().width - padding * 2.).min(px(384.));
        markup! {
            <div size_full flex flex_col items_center justify_center gap_6 bg={theme.muted} p={padding}>
                <div flex w={width} flex_col gap_6>
                    {logo(cx)}
                    {self.card(cx)}
                    {self.terms(cx)}
                </div>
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

/// The centered "Acme Inc." logo: an icon in a small primary box and the name.
fn logo(cx: &Context<Login03>) -> impl IntoElement {
    let theme = cx.theme();
    markup! {
        <div flex items_center justify_center gap_2 text_size={theme.text_base} line_height={px(24.)} font_weight={FontWeight::MEDIUM}>
            <div flex size_6 items_center justify_center rounded={theme.radius_md} bg={theme.primary} text_color={theme.primary_foreground}>
                {Icon::new(IconName::GalleryVerticalEnd)}
            </div>
            "Acme Inc."
        </div>
    }
}

/// A brand logo of the blocks assets, sized like an icon in a button.
fn brand_logo(path: &'static str, theme: &Theme) -> impl IntoElement {
    svg().path(path).size_4().text_color(theme.foreground)
}

/// "Don't have an account? Sign up", with an underlined link that turns `primary` on hover.
fn sign_up(primary: Hsla) -> impl IntoElement {
    markup! {
        <FieldDescription flex justify_center>
            "Don't have an account? "
            <div id="sign-up" underline cursor_pointer hover={move |style| style.underline().text_color(primary)}>
                "Sign up"
            </div>
        </FieldDescription>
    }
}

/// Underlines every link of [`TERMS`] and colors the hovered one `primary`.
fn link_highlights(hovered: Option<usize>, primary: Hsla) -> Vec<(Range<usize>, HighlightStyle)> {
    TERMS_LINKS
        .iter()
        .enumerate()
        .flat_map(|(ix, link)| {
            let style = link_style((hovered == Some(ix)).then_some(primary));
            words(link.clone()).map(move |word| (word, style))
        })
        .collect()
}

/// An underlined link, in `color` or in the color of the text.
fn link_style(color: Option<Hsla>) -> HighlightStyle {
    HighlightStyle {
        color,
        underline: Some(UnderlineStyle {
            thickness: px(1.),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// The words of a link of [`TERMS`], underlined one by one: GPUI draws the second line of an
/// underline that wraps from the left edge of centered text.
fn words(link: Range<usize>) -> impl Iterator<Item = Range<usize>> {
    TERMS[link.clone()].split(' ').scan(link.start, |start, word| {
        let range = *start..*start + word.len();
        *start = range.end + 1;
        Some(range)
    })
}
