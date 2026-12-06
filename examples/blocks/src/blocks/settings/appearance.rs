//! The Appearance tab: the theme and the sidebar, applied at once.

use gpui::{Context, IntoElement, SharedString, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use super::Settings;

/// The appearance card: a light or dark theme toggle and a switch that shows the sidebar.
pub(super) fn appearance_card(settings: &Settings, cx: &Context<Settings>) -> impl IntoElement {
    let (label, switch) = (cx.entity(), cx.entity());
    markup! {
        <Card>
            <CardHeader>
                <CardTitle>"Appearance"</CardTitle>
                <CardDescription>"Changes apply right away."</CardDescription>
            </CardHeader>
            <CardContent>
                <FieldGroup>
                    <Field>
                        <FieldLabel>"Theme"</FieldLabel>
                        <ToggleGroup
                            variant={ToggleVariant::Outline}
                            value={[theme_value(cx.theme().mode())]}
                            on_change={|value: Vec<SharedString>, _, cx| {
                                if let Some(mode) = value.first().map(|value| theme_mode(value)) {
                                    Theme::set_mode(mode, cx);
                                }
                            }}
                        >
                            <ToggleGroupItem value="light" icon={IconName::Sun}>"Light"</ToggleGroupItem>
                            <ToggleGroupItem value="dark" icon={IconName::Moon}>"Dark"</ToggleGroupItem>
                        </ToggleGroup>
                        <FieldDescription>"The color scheme of the whole window."</FieldDescription>
                    </Field>
                    <Field orientation={FieldOrientation::Horizontal}>
                        <FieldContent>
                            <FieldLabel on_click={move |_, _, cx| label.update(cx, |this, cx| {
                                this.sidebar_open = !this.sidebar_open;
                                cx.notify();
                            })}>
                                "Show the sidebar"
                            </FieldLabel>
                            <FieldDescription>"Hide it to give the page the full width."</FieldDescription>
                        </FieldContent>
                        <Switch
                            checked={settings.sidebar_open}
                            on_change={move |checked, _, cx| switch.update(cx, |this, cx| {
                                this.sidebar_open = checked;
                                cx.notify();
                            })}
                        />
                    </Field>
                </FieldGroup>
            </CardContent>
        </Card>
    }
}

/// The toggle value of a theme mode.
fn theme_value(mode: ThemeMode) -> &'static str {
    match mode {
        ThemeMode::Light => "light",
        ThemeMode::Dark => "dark",
    }
}

/// The theme mode of a toggle value.
fn theme_mode(value: &str) -> ThemeMode {
    if value == "dark" {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    }
}
