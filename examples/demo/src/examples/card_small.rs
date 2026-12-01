use gpui::{App, IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const FEATURES: [&str; 3] = [
    "Choose a schedule (daily, or weekly).",
    "Send to channels or specific teammates.",
    "Include charts, tables, and key metrics.",
];

pub fn card_small(cx: &App) -> impl IntoElement {
    markup! {
        <Card size={CardSize::Small} w={px(320.)}>
            <CardHeader>
                <CardTitle>"Scheduled reports"</CardTitle>
                <CardDescription>"Weekly snapshots. No more manual exports."</CardDescription>
            </CardHeader>
            <CardContent>
                <div flex flex_col gap_2 py_2 text_sm>
                    for feature in FEATURES {
                        <div flex gap_2>
                            {Icon::new(IconName::ChevronRight).mt_0p5().flex_none().text_color(cx.theme().muted_foreground)}
                            <div flex_1 min_w_0>{feature}</div>
                        </div>
                    }
                </div>
            </CardContent>
            <CardFooter flex_col gap_2>
                <Button size={ButtonSize::Small} w_full>"Set up scheduled reports"</Button>
                <Button variant={ButtonVariant::Outline} size={ButtonSize::Small} w_full>"See what's new"</Button>
            </CardFooter>
        </Card>
    }
}
