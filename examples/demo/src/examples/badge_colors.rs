use gpui::{App, IntoElement, div, prelude::*, rgb};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn badge_colors(cx: &App) -> impl IntoElement {
    let [blue, green, sky, purple, red] = if cx.theme().mode() == ThemeMode::Dark {
        [
            (0x162456, 0x8ec5ff),
            (0x032e15, 0x7bf1a8),
            (0x052f4a, 0x74d4ff),
            (0x3c0366, 0xdab2ff),
            (0x460809, 0xffa2a2),
        ]
    } else {
        [
            (0xeff6ff, 0x1447e6),
            (0xf0fdf4, 0x008236),
            (0xf0f9ff, 0x0069a8),
            (0xfaf5ff, 0x8200db),
            (0xfef2f2, 0xc10007),
        ]
    };
    markup! {
        <div flex flex_wrap gap_2>
            <Badge bg={rgb(blue.0)} text_color={rgb(blue.1)}>"Blue"</Badge>
            <Badge bg={rgb(green.0)} text_color={rgb(green.1)}>"Green"</Badge>
            <Badge bg={rgb(sky.0)} text_color={rgb(sky.1)}>"Sky"</Badge>
            <Badge bg={rgb(purple.0)} text_color={rgb(purple.1)}>"Purple"</Badge>
            <Badge bg={rgb(red.0)} text_color={rgb(red.1)}>"Red"</Badge>
        </div>
    }
}
