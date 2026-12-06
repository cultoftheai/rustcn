//! The four stat cards at the top of the page (`section-cards.tsx`).

use std::sync::Arc;

use gpui::{
    App, Background, BoxShadow, FontFeatures, FontWeight, IntoElement, black, div,
    linear_color_stop, linear_gradient, point, prelude::*, px, relative,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use super::layout::Layout;

/// The card width from which the value grows to `text-3xl` (`@[250px]/card`).
const LARGE_VALUE_WIDTH: f32 = 250.;

/// One stat card.
struct SectionCard {
    description: &'static str,
    value: &'static str,
    trend: IconName,
    change: &'static str,
    headline: &'static str,
    detail: &'static str,
}

const CARDS: [SectionCard; 4] = [
    SectionCard {
        description: "Total Revenue",
        value: "$1,250.00",
        trend: IconName::TrendingUp,
        change: "+12.5%",
        headline: "Trending up this month",
        detail: "Visitors for the last 6 months",
    },
    SectionCard {
        description: "New Customers",
        value: "1,234",
        trend: IconName::TrendingDown,
        change: "-20%",
        headline: "Down 20% this period",
        detail: "Acquisition needs attention",
    },
    SectionCard {
        description: "Active Accounts",
        value: "45,678",
        trend: IconName::TrendingUp,
        change: "+12.5%",
        headline: "Strong user retention",
        detail: "Engagement exceed targets",
    },
    SectionCard {
        description: "Growth Rate",
        value: "4.5%",
        trend: IconName::TrendingUp,
        change: "+4.5%",
        headline: "Steady performance increase",
        detail: "Meets growth projections",
    },
];

/// The grid of the stat cards: one column, two from a 576px main column, four from 1024px.
pub(super) fn section_cards(layout: Layout, cx: &App) -> impl IntoElement {
    let large_value = layout.card_width() >= px(LARGE_VALUE_WIDTH);
    markup! {
        <div grid grid_cols={layout.card_columns()} gap_4 px={layout.padding()}>
            for card in &CARDS {
                {section_card(card, large_value, cx)}
            }
        </div>
    }
}

fn section_card(card: &SectionCard, large_value: bool, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    markup! {
        <Card bg={card_background(theme)} shadow={card_shadow(theme)}>
            <CardHeader>
                <CardDescription>{card.description}</CardDescription>
                {value_title(card.value, large_value, theme)}
                <CardAction>
                    <Badge variant={BadgeVariant::Outline}>
                        {Icon::new(card.trend).size_3()}
                        {card.change}
                    </Badge>
                </CardAction>
            </CardHeader>
            <CardFooter flex_col items_start gap_1p5 text_size={theme.text_sm}>
                <div flex gap_2 line_clamp={1} font_weight={FontWeight::MEDIUM}>
                    {card.headline}
                    {Icon::new(card.trend).size_4()}
                </div>
                <div text_color={theme.muted_foreground}>{card.detail}</div>
            </CardFooter>
        </Card>
    }
}

/// The value in `text-2xl`, or `text-3xl` in a card at least 250px wide, semibold, with
/// tabular figures.
fn value_title(value: &'static str, large: bool, theme: &Theme) -> CardTitle {
    let size = if large { theme.text_3xl } else { theme.text_2xl };
    let mut title = CardTitle::new()
        .text_size(size)
        .line_height(relative(1.375))
        .font_weight(FontWeight::SEMIBOLD)
        .child(value);
    title.text_style().get_or_insert_with(Default::default).font_features =
        Some(FontFeatures(Arc::new(vec![("tnum".into(), 1)])));
    title
}

/// A gradient from the primary color at 5% at the bottom to the card color at the top in light
/// mode (`bg-linear-to-t from-primary/5 to-card`), the card color in dark mode. The bottom
/// color is blended over the card: GPUI does not interpolate a translucent stop like CSS.
fn card_background(theme: &Theme) -> Background {
    if theme.mode() == ThemeMode::Dark {
        return theme.card.into();
    }
    linear_gradient(
        0.,
        linear_color_stop(theme.card.blend(theme.primary.opacity(0.05)), 0.),
        linear_color_stop(theme.card, 1.),
    )
}

/// The 1px ring of a card in the foreground color at 10%, under `shadow-xs`.
fn card_shadow(theme: &Theme) -> Vec<BoxShadow> {
    vec![
        BoxShadow {
            color: theme.foreground.opacity(0.1),
            offset: point(px(0.), px(0.)),
            blur_radius: px(0.),
            spread_radius: px(1.),
        },
        BoxShadow {
            color: black().opacity(0.05),
            offset: point(px(0.), px(1.)),
            blur_radius: px(2.),
            spread_radius: px(0.),
        },
    ]
}
