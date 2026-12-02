use std::time::Duration;

use gpui::{App, FontWeight, IntoElement, div, prelude::*, px, relative};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const SOURCES: [(&str, &str, &str, &str); 5] = [
    (
        "https://nextjs.org/docs/app/getting-started/linking-and-navigating#streaming",
        "Linking and Navigating",
        "How the App Router streams a route to the browser.",
        "nextjs.org",
    ),
    (
        "https://react.dev/reference/react/Suspense",
        "<Suspense>",
        "Display a fallback until its children have finished loading.",
        "react.dev",
    ),
    (
        "https://react.dev/reference/rsc/server-components",
        "Server Components",
        "Components that render ahead of time, on the server.",
        "react.dev",
    ),
    (
        "https://nextjs.org/docs/app/api-reference/file-conventions/loading",
        "loading.js",
        "Show an instant loading state for a route segment.",
        "nextjs.org",
    ),
    (
        "https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Transfer-Encoding",
        "Transfer-Encoding",
        "Send a response as a series of chunks.",
        "developer.mozilla.org",
    ),
];

const PARAGRAPHS: [&[(&str, usize)]; 3] = [
    &[(
        "Next.js streams a route in chunks, so the page shows up before every request finishes.",
        0,
    )],
    &[
        (
            "Wrap a slow part of the page in a Suspense boundary and React sends the fallback first. When the data resolves, the finished HTML streams into the same response and replaces the fallback, with no extra request from the browser.",
            1,
        ),
        (
            "Server Components help here, because their code never ships to the browser.",
            2,
        ),
    ],
    &[
        (
            "A loading.tsx file does the same for a whole route segment.",
            3,
        ),
        (
            "It all runs over chunked transfer encoding, so there is nothing extra to set up.",
            4,
        ),
    ],
];

pub fn inline_citation_demo(cx: &App) -> impl IntoElement {
    markup! {
        <div
            flex
            flex_col
            w_full
            max_w={px(384.)}
            gap_3
            py_6
            text_size={cx.theme().text_sm}
            line_height={relative(1.625)}
        >
            for sentences in PARAGRAPHS {
                <div flex flex_wrap items_center gap_x={px(3.)}>
                    for &(text, ix) in sentences {
                        for word in text.split_whitespace() {
                            <div>{word}</div>
                        }
                        {citation(ix, cx)}
                    }
                </div>
            }
        </div>
    }
}

fn citation(ix: usize, cx: &App) -> impl IntoElement {
    let (url, title, description, host) = SOURCES[ix];
    markup! {
        <HoverCard
            id={("inline-citation", ix)}
            delay={Duration::from_millis(10)}
            close_delay={Duration::from_millis(100)}
            flex
            flex_col
            gap_1
            trigger=<Button
                id={("citation", ix)}
                variant={ButtonVariant::Secondary}
                size={ButtonSize::ExtraSmall}
            >
                {host}
            </Button>
        >
            <div font_weight={FontWeight::MEDIUM}>{title}</div>
            <div text_color={cx.theme().muted_foreground}>{description}</div>
            <div
                id={("source-link", ix)}
                text_xs
                text_color={cx.theme().muted_foreground}
                cursor_pointer
                hover={|style| style.underline()}
                on_click={move |_, _, cx| cx.open_url(url)}
            >
                {host}
            </div>
        </HoverCard>
    }
}
