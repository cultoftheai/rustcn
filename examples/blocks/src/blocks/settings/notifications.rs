//! The Notifications tab: one switch per kind of email or push notification.

use gpui::{AnyElement, Context, IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use super::{Settings, account::saved_toast};

/// A notification setting: its label and what it sends.
struct Notification {
    title: &'static str,
    description: &'static str,
}

const NOTIFICATIONS: [Notification; 4] = [
    Notification {
        title: "Security alerts",
        description: "Sign-ins from new devices and password changes.",
    },
    Notification {
        title: "Product updates",
        description: "New features and changes to your plan.",
    },
    Notification {
        title: "Weekly digest",
        description: "A summary of the activity in your projects, every Monday.",
    },
    Notification {
        title: "Marketing emails",
        description: "Offers, events and news from the team.",
    },
];

/// The number of notification settings.
pub(super) const COUNT: usize = NOTIFICATIONS.len();

/// Security alerts and product updates on, the rest off.
pub(super) const DEFAULTS: [bool; COUNT] = [true, true, false, false];

/// The notifications card: a switch per setting, saved by the button of its footer.
pub(super) fn notifications_card(settings: &Settings, cx: &Context<Settings>) -> impl IntoElement {
    let rows: Vec<AnyElement> = NOTIFICATIONS
        .iter()
        .enumerate()
        .map(|(ix, notification)| notification_row(ix, notification, settings.notifications[ix], cx))
        .collect();
    markup! {
        <Card>
            <CardHeader>
                <CardTitle>"Notifications"</CardTitle>
                <CardDescription>"Choose what we email you about."</CardDescription>
            </CardHeader>
            <CardContent>
                <FieldGroup>{..rows}</FieldGroup>
            </CardContent>
            <CardFooter>
                <Button on_click={|_, _, cx| saved_toast("Notifications saved", cx)}>"Save preferences"</Button>
            </CardFooter>
        </Card>
    }
}

/// A horizontal field: the title and description of the setting, and its switch.
fn notification_row(
    ix: usize,
    notification: &Notification,
    checked: bool,
    cx: &Context<Settings>,
) -> AnyElement {
    let (label, switch) = (cx.entity(), cx.entity());
    markup! {
        <Field orientation={FieldOrientation::Horizontal}>
            <FieldContent>
                <FieldLabel
                    id={("notification-label", ix)}
                    on_click={move |_, _, cx| label.update(cx, |this, cx| {
                        this.notifications[ix] = !this.notifications[ix];
                        cx.notify();
                    })}
                >
                    {notification.title}
                </FieldLabel>
                <FieldDescription>{notification.description}</FieldDescription>
            </FieldContent>
            <Switch
                id={("notification", ix)}
                checked={checked}
                on_change={move |checked, _, cx| switch.update(cx, |this, cx| {
                    this.notifications[ix] = checked;
                    cx.notify();
                })}
            />
        </Field>
    }
    .into_any_element()
}
