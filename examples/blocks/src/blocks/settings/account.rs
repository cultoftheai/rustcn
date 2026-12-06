//! The Account tab: the profile form.

use gpui::{App, Context, Focusable, IntoElement, Window, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use super::Settings;

/// The profile card: name, email and bio, saved by the button of its footer.
pub(super) fn account_card(settings: &Settings, cx: &Context<Settings>) -> impl IntoElement {
    let (name, email, bio) = (
        settings.name.clone(),
        settings.email.clone(),
        settings.bio.clone(),
    );
    let invalid = settings.email_invalid;
    markup! {
        <Card>
            <CardHeader>
                <CardTitle>"Profile"</CardTitle>
                <CardDescription>"This is how others see you on the site."</CardDescription>
            </CardHeader>
            <CardContent>
                <FieldGroup>
                    <Field>
                        <FieldLabel on_click={move |_, window, cx| window.focus(&name.focus_handle(cx))}>
                            "Name"
                        </FieldLabel>
                        <Input state={&settings.name} placeholder="Your name" />
                    </Field>
                    <Field invalid={invalid}>
                        <FieldLabel on_click={move |_, window, cx| window.focus(&email.focus_handle(cx))}>
                            "Email"
                        </FieldLabel>
                        <Input state={&settings.email} placeholder="m@example.com" invalid={invalid} />
                        if invalid {
                            <FieldError>"Enter a valid email address."</FieldError>
                        } else {
                            <FieldDescription>"We send account notices to this address."</FieldDescription>
                        }
                    </Field>
                    <Field>
                        <FieldLabel on_click={move |_, window, cx| window.focus(&bio.focus_handle(cx))}>
                            "Bio"
                        </FieldLabel>
                        <Textarea state={&settings.bio} placeholder="Tell us a little about yourself" />
                        <FieldDescription>"A few words shown on your profile."</FieldDescription>
                    </Field>
                </FieldGroup>
            </CardContent>
            <CardFooter>
                <Button on_click={cx.listener(|this, _, window, cx| this.save_profile(window, cx))}>
                    "Save changes"
                </Button>
            </CardFooter>
        </Card>
    }
}

impl Settings {
    /// Checks the email and confirms the save with a toast, or shows the email error.
    fn save_profile(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.email_invalid = !self.email.read(cx).text().contains('@');
        if !self.email_invalid {
            saved_toast("Profile saved", cx);
        }
        cx.notify();
    }
}

/// Shows a toast confirming that `title` was saved.
pub(super) fn saved_toast(title: &'static str, cx: &mut App) {
    Toaster::add(
        Toast::new()
            .title(title)
            .description("Your changes are live."),
        cx,
    );
}
