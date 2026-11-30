//! The sign-up form card and the dialog summarising a valid submission.

use gpui::{
    App, ClickEvent, Context, Div, Entity, FontWeight, SharedString, Window, div, prelude::*,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use crate::app::Demo;

/// The values entered in the form.
#[derive(Clone, Debug, PartialEq)]
pub struct Submission {
    name: SharedString,
    email: SharedString,
    accepted: bool,
    notifications: bool,
}

impl Submission {
    /// Reasons why the submission is invalid; empty when it is valid.
    fn problems(&self) -> Vec<&'static str> {
        [
            (self.name.trim().is_empty(), "Name is required."),
            (!self.email.contains('@'), "Email must contain an @."),
            (!self.accepted, "You must accept the terms."),
        ]
        .into_iter()
        .filter_map(|(failed, problem)| failed.then_some(problem))
        .collect()
    }
}

/// State of the sign-up form; `submitted` holds the data shown in the open dialog.
pub struct Form {
    name: Entity<InputState>,
    email: Entity<InputState>,
    accepted: bool,
    notifications: bool,
    problems: Vec<&'static str>,
    submitted: Option<Submission>,
}

impl Form {
    /// Creates an empty form with its input entities.
    pub fn new(window: &mut Window, cx: &mut App) -> Self {
        Self {
            name: cx.new(|cx| InputState::new(window, cx)),
            email: cx.new(|cx| InputState::new(window, cx)),
            accepted: false,
            notifications: true,
            problems: Vec::new(),
            submitted: None,
        }
    }

    fn submission(&self, cx: &App) -> Submission {
        Submission {
            name: self.name.read(cx).text(),
            email: self.email.read(cx).text(),
            accepted: self.accepted,
            notifications: self.notifications,
        }
    }

    fn submit(&mut self, cx: &App) {
        let submission = self.submission(cx);
        self.problems = submission.problems();
        self.submitted = self.problems.is_empty().then_some(submission);
    }

    fn reset(&mut self, cx: &mut App) {
        self.name.update(cx, |state, cx| state.clear(cx));
        self.email.update(cx, |state, cx| state.clear(cx));
        self.accepted = false;
        self.submitted = None;
    }
}

impl Demo {
    /// The form card: fields, toggles, validation alert and the submit button.
    pub(crate) fn render_form(&self, cx: &Context<Self>) -> Card {
        let form = &self.form;
        markup! {
            <Card flex_1 min_w={gpui::px(420.)}>
                <CardHeader>
                    <CardTitle>"Create an account"</CardTitle>
                    <CardDescription>"Labels, inputs and toggles, validated with if blocks."</CardDescription>
                </CardHeader>
                <CardContent flex flex_col gap_5>
                    {field("Name", &form.name, "Ada Lovelace")}
                    {field("Email", &form.email, "ada@example.com")}
                    <div flex items_center justify_between gap_4>
                        <div flex flex_col gap_1>
                            <Label>"Email notifications"</Label>
                            <div text_xs text_color={cx.theme().muted_foreground}>
                                "Product news, at most once a month."
                            </div>
                        </div>
                        <Switch
                            id="notifications"
                            checked={form.notifications}
                            on_change={Self::on_toggle(cx, |this, on| this.form.notifications = on)}
                        />
                    </div>
                    <Checkbox
                        id="terms"
                        checked={form.accepted}
                        on_change={Self::on_toggle(cx, |this, on| this.form.accepted = on)}
                    >
                        "I accept the terms and conditions"
                    </Checkbox>
                    if !form.problems.is_empty() {
                        <Alert variant={AlertVariant::Destructive} title="Please fix the following">
                            for problem in &form.problems {
                                <div text_sm>{format!("• {problem}")}</div>
                            }
                        </Alert>
                    }
                </CardContent>
                <CardFooter justify_end>
                    <Button on_click={cx.listener(Self::submit_form)}>"Submit"</Button>
                </CardFooter>
            </Card>
        }
    }

    /// The confirmation dialog, open while a valid submission is pending.
    pub(crate) fn render_dialog(&self, cx: &Context<Self>) -> Dialog {
        let submitted = self.form.submitted.as_ref();
        let theme = cx.theme();
        markup! {
            <Dialog
                open={submitted.is_some()}
                on_close={Self::dismiss_handler(cx)}
                title="Check your details"
                description="The form is valid. Confirm to create the account."
                footer=<>
                    <Button variant={ButtonVariant::Outline} on_click={cx.listener(|this, _, _, cx| this.dismiss_dialog(cx))}>
                        "Cancel"
                    </Button>
                    <Button on_click={cx.listener(Self::confirm_dialog)}>"Create account"</Button>
                </>
            >
                if let Some(submission) = submitted {
                    <div flex flex_col>
                        {summary_row("Name", submission.name.clone(), theme)}
                        {summary_row("Email", submission.email.clone(), theme)}
                        {summary_row("Notifications", on_off(submission.notifications).into(), theme)}
                    </div>
                }
            </Dialog>
        }
    }

    /// Closes the dialog without touching the form.
    pub(crate) fn dismiss_dialog(&mut self, cx: &mut Context<Self>) {
        self.form.submitted = None;
        cx.notify();
    }

    fn dismiss_handler(cx: &Context<Self>) -> impl Fn(&mut Window, &mut App) + 'static {
        let view = cx.weak_entity();
        move |_, cx| {
            view.update(cx, |this, cx| this.dismiss_dialog(cx)).ok();
        }
    }

    fn submit_form(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.form.submit(cx);
        cx.notify();
    }

    fn confirm_dialog(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.form.reset(cx);
        cx.notify();
    }
}

fn field(label: &'static str, state: &Entity<InputState>, placeholder: &'static str) -> Div {
    markup! {
        <div flex flex_col gap_2>
            <Label>{label}</Label>
            <Input {state} {placeholder} />
        </div>
    }
}

fn summary_row(label: &'static str, value: SharedString, theme: &Theme) -> Div {
    markup! {
        <div flex justify_between py_2 border_b_1 border_color={theme.border} text_sm>
            <div text_color={theme.muted_foreground}>{label}</div>
            <div font_weight={FontWeight::MEDIUM}>{value}</div>
        </div>
    }
}

fn on_off(enabled: bool) -> &'static str {
    if enabled { "On" } else { "Off" }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn submission(name: &str, email: &str, accepted: bool) -> Submission {
        Submission {
            name: name.to_string().into(),
            email: email.to_string().into(),
            accepted,
            notifications: false,
        }
    }

    #[test]
    fn valid_submission_has_no_problems() {
        assert!(
            submission("Ada", "ada@example.com", true)
                .problems()
                .is_empty()
        );
    }

    #[test]
    fn every_problem_is_reported() {
        assert_eq!(
            submission("  ", "ada", false).problems(),
            [
                "Name is required.",
                "Email must contain an @.",
                "You must accept the terms."
            ]
        );
    }
}
