use std::time::Duration;

use gpui::{App, FontWeight, IntoElement, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const INPUT: u32 = 8420;
const OUTPUT: u32 = 1260;
const REASONING: u32 = 980;
const LIMIT: u32 = 128_000;
const USED: u32 = INPUT + OUTPUT + REASONING;

const ROWS: [(&str, u32); 3] = [
    ("Input", INPUT),
    ("Output", OUTPUT),
    ("Reasoning", REASONING),
];

fn format_tokens(value: u32) -> String {
    if value < 1000 {
        return value.to_string();
    }
    let thousands = format!("{:.1}", f64::from(value) / 1000.);
    format!("{}k", thousands.trim_end_matches(".0"))
}

pub fn context_demo(cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    let percent = (USED as f32 / LIMIT as f32 * 100.).round();
    markup! {
        <div flex justify_center py_12>
            <HoverCard
                delay={Duration::from_millis(10)}
                close_delay={Duration::from_millis(100)}
                gap_3
                trigger=<Button variant={ButtonVariant::Outline} size={ButtonSize::Small}>
                    {format!("{percent}% context")}
                </Button>
            >
                <div flex items_center justify_between gap_3>
                    <div font_weight={FontWeight::MEDIUM}>"Context"</div>
                    <div text_color={theme.muted_foreground}>
                        {format!("{} / {}", format_tokens(USED), format_tokens(LIMIT))}
                    </div>
                </div>
                <Progress value={percent} />
                <div flex flex_col gap_1>
                    for (label, value) in ROWS {
                        <div flex justify_between gap_3>
                            <div text_color={theme.muted_foreground}>{label}</div>
                            <div>{format_tokens(value)}</div>
                        </div>
                    }
                </div>
            </HoverCard>
        </div>
    }
}
