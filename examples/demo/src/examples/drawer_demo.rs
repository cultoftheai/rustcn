use gpui::{
    Context, FontWeight, Hsla, IntoElement, Render, SharedString, Window, div, prelude::*, px,
    relative, transparent_black,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const DELIVERY_TIMES: [(&str, &str, &str, Option<&str>); 5] = [
    (
        "asap",
        "Standard delivery",
        "25–35 min · Driver assigned now",
        Some("Fastest"),
    ),
    ("5-00", "5:00 PM – 5:15 PM", "Prep starts at 4:45 PM", None),
    (
        "5-30",
        "5:30 PM – 5:45 PM",
        "Good if you're heading home",
        None,
    ),
    (
        "6-00",
        "6:00 PM – 6:15 PM",
        "Most popular · High demand",
        None,
    ),
    (
        "6-30",
        "6:30 PM – 6:45 PM",
        "Last slot before kitchen closes",
        None,
    ),
];

pub struct DrawerDemo {
    open: bool,
    delivery_time: SharedString,
}

impl DrawerDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            open: false,
            delivery_time: "asap".into(),
        }
    }

    fn confirm(&mut self, cx: &mut Context<Self>) {
        let Some((_, label, _, _)) = DELIVERY_TIMES
            .iter()
            .find(|(value, ..)| *value == self.delivery_time.as_ref())
        else {
            return;
        };
        self.open = false;
        Toaster::add(
            Toast::new()
                .title("Delivery time confirmed")
                .description(*label),
            cx,
        );
        cx.notify();
    }
}

impl Render for DrawerDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let mobile = window.viewport_size().width < px(768.);
        let direction = if mobile {
            DrawerSwipeDirection::Down
        } else {
            DrawerSwipeDirection::Right
        };
        let theme = cx.theme();
        let dark = theme.mode() == ThemeMode::Dark;
        let card = |value: &str| -> (Hsla, Hsla) {
            match (self.delivery_time == value, dark) {
                (false, _) => (transparent_black(), theme.border),
                (true, false) => (theme.primary.opacity(0.05), theme.primary.opacity(0.3)),
                (true, true) => (theme.primary.opacity(0.1), theme.primary.opacity(0.2)),
            }
        };
        markup! {
            <div>
                <Button
                    variant={ButtonVariant::Secondary}
                    on:click={cx.listener(|this, _, _, cx| {
                        this.open = true;
                        cx.notify();
                    })}
                >
                    "Open Drawer"
                </Button>
                <Drawer
                    open={self.open}
                    swipe_direction={direction}
                    show_swipe_handle={mobile}
                    title="Pick a delivery time"
                    description="We'll prepare your order as soon as possible."
                    footer=<DrawerFooter>
                        <Button
                            h={px(34.)}
                            on:click={cx.listener(|this, _, _, cx| this.confirm(cx))}
                        >
                            "Confirm Delivery Time"
                        </Button>
                        <Button
                            variant={ButtonVariant::Outline}
                            on:click={cx.listener(|this, _, _, cx| {
                                this.open = false;
                                cx.notify();
                            })}
                        >
                            "Cancel"
                        </Button>
                    </DrawerFooter>
                    on_close={{
                        let view = view.clone();
                        move |_, cx| {
                            view.update(cx, |this, cx| {
                                this.open = false;
                                cx.notify();
                            })
                        }
                    }}
                >
                    <div id="delivery-times" flex_1 min_h_0 overflow_y_scroll p_4>
                        <RadioGroup
                            gap_2
                            value={self.delivery_time.clone()}
                            on_change={move |value, _, cx| view.update(cx, |this, cx| {
                                this.delivery_time = value;
                                cx.notify();
                            })}
                        >
                            for (value, label, description, badge) in DELIVERY_TIMES {
                                <RadioGroupItem
                                    value={value}
                                    flex_row_reverse
                                    items_start
                                    gap_2
                                    p_2p5
                                    border_1
                                    rounded={theme.radius_lg}
                                    bg={card(value).0}
                                    border_color={card(value).1}
                                >
                                    <div flex flex_col flex_1 min_w_0 gap_0p5>
                                        <div
                                            flex
                                            items_center
                                            gap_2
                                            text_size={theme.text_sm}
                                            font_weight={FontWeight::MEDIUM}
                                            line_height={relative(1.375)}
                                        >
                                            {label}
                                            if let Some(badge) = badge {
                                                <Badge variant={BadgeVariant::Secondary}>{badge}</Badge>
                                            }
                                        </div>
                                        <div
                                            text_size={theme.text_sm}
                                            font_weight={FontWeight::NORMAL}
                                            line_height={px(21.)}
                                            text_color={theme.muted_foreground}
                                        >
                                            {description}
                                        </div>
                                    </div>
                                </RadioGroupItem>
                            }
                        </RadioGroup>
                    </div>
                </Drawer>
            </div>
        }
    }
}
