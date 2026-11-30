use gpui::{App, IntoElement, prelude::*, px, rgb};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn alert_colors(cx: &App) -> impl IntoElement {
    let (background, border, foreground) = if cx.theme().mode() == ThemeMode::Dark {
        (rgb(0x451a03), rgb(0x78350f), rgb(0xfffbeb))
    } else {
        (rgb(0xfffbeb), rgb(0xfde68a), rgb(0x78350f))
    };
    markup! {
        <Alert
            max_w={px(448.)}
            bg={background}
            border_color={border}
            text_color={foreground}
            icon={Icon::new(IconName::TriangleAlert)}
            title="Your subscription will expire in 3 days."
            description="Renew now to avoid service interruption or upgrade to a paid plan to continue using the service."
        />
    }
}
