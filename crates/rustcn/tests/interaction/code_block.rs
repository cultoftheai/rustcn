//! Window tests of `CodeBlock`.

use gpui::{Modifiers, SharedString, TestAppContext, div, point, prelude::*, px};
use rustcn::{
    CodeBlock, CodeBlockActions, CodeBlockContent, CodeBlockCopyButton, CodeBlockHeader,
    CodeBlockLine, CodeBlockTitle, Message, Trace, TraceCollapsible, TraceCollapsibleContent,
    TraceCollapsibleTrigger, TraceLine, TraceTitle,
};

use crate::support::{click, measure, open_window, rerender};

fn block_with(text: &'static str) -> CodeBlock {
    CodeBlock::new().child(CodeBlockContent::new().child(text))
}

fn clipboard_text(cx: &mut gpui::VisualTestContext) -> Option<String> {
    cx.read_from_clipboard().and_then(|item| item.text())
}

#[gpui::test]
fn empty_line_keeps_its_height(cx: &mut TestAppContext) {
    let with_empty_line = measure(cx, || block_with("a\n\nb").into_any_element());
    let with_text_line = measure(cx, || block_with("a\nx\nb").into_any_element());
    assert_eq!(with_empty_line.height, with_text_line.height);
}

#[gpui::test]
fn long_title_stays_on_one_line(cx: &mut TestAppContext) {
    let header = |title: String| {
        div().w(px(200.)).child(
            CodeBlock::new()
                .child(CodeBlockHeader::new().child(CodeBlockTitle::new().child(title))),
        )
    };
    let long = measure(cx, move || header("x".repeat(200)).into_any_element());
    let short = measure(cx, move || header("Logs".to_string()).into_any_element());
    assert_eq!(long.height, short.height);
}

#[gpui::test]
fn wrap_makes_a_long_line_taller(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        let block = |selector: &'static str, wrap: bool| {
            div()
                .w(px(300.))
                .debug_selector(move || selector.into())
                .child(
                    CodeBlock::new()
                        .child(CodeBlockContent::new().wrap(wrap).child("word ".repeat(40))),
                )
        };
        div()
            .flex()
            .flex_col()
            .items_start()
            .child(block("scrolled", false))
            .child(block("wrapped", true))
            .into_any_element()
    });
    rerender(cx);
    let scrolled = cx.debug_bounds("scrolled").expect("block was not rendered");
    let wrapped = cx.debug_bounds("wrapped").expect("block was not rendered");
    assert!(
        wrapped.size.height > scrolled.size.height,
        "wrapped {wrapped:?}, scrolled {scrolled:?}"
    );
}

#[gpui::test]
fn max_h_caps_the_content(cx: &mut TestAppContext) {
    let logs = (1..=40)
        .map(|n| format!("line {n}"))
        .collect::<Vec<_>>()
        .join("\n");
    let size = measure(cx, move || {
        CodeBlock::new()
            .child(CodeBlockContent::new().max_h(px(192.)).child(logs.clone()))
            .into_any_element()
    });
    assert!(size.height <= px(194.), "{size:?}");
    assert!(size.height > px(190.), "{size:?}");
}

#[gpui::test]
fn copy_button_writes_value_to_clipboard(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        div()
            .flex()
            .child(
                div()
                    .debug_selector(|| "copy".into())
                    .child(CodeBlockCopyButton::new().value("pnpm add ai")),
            )
            .into_any_element()
    });
    click(cx, "copy");
    assert_eq!(clipboard_text(cx), Some("pnpm add ai".to_string()));
}

#[gpui::test]
fn floating_copy_button_copies(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        div()
            .w(px(300.))
            .debug_selector(|| "block".into())
            .child(
                CodeBlock::new()
                    .child(
                        CodeBlockActions::new().child(CodeBlockCopyButton::new().value("output")),
                    )
                    .child(CodeBlockContent::new().child("output")),
            )
            .into_any_element()
    });
    let bounds = cx.debug_bounds("block").expect("block was not rendered");
    cx.simulate_mouse_move(bounds.center(), None, Modifiers::none());
    let button = point(bounds.right() - px(20.), bounds.top() + px(20.));
    cx.simulate_click(button, Modifiers::none());
    assert_eq!(clipboard_text(cx), Some("output".to_string()));
}

#[gpui::test]
fn wrapped_block_next_to_a_long_line_keeps_its_height(cx: &mut TestAppContext) {
    let line: SharedString = "Error: The model \"anthropic/claude-sonnet-4.5\" returned an error: Request too large. The prompt is 212,431 tokens and the context window is 200,000 tokens. Remove some messages or summarize the conversation and try again.".into();
    let cx = open_window(cx, move |_, _| {
        let block = |wrap: bool| {
            CodeBlock::new().child(CodeBlockContent::new().wrap(wrap).child(line.clone()))
        };
        div()
            .flex()
            .flex_col()
            .items_start()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(800.))
                    .p_10()
                    .child(
                        div()
                            .debug_selector(|| "example".into())
                            .flex()
                            .flex_col()
                            .w_full()
                            .max_w(px(448.))
                            .gap_4()
                            .child(block(false))
                            .child(block(true)),
                    ),
            )
            .into_any_element()
    });
    rerender(cx);
    let example = cx
        .debug_bounds("example")
        .expect("example was not rendered");
    assert!(
        example.size.height < px(220.),
        "one line, five lines and a gap, not {example:?}"
    );
}

#[gpui::test]
fn wrapped_lines_keep_their_height_when_the_content_scrolls(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        let line = |selector: &'static str, text: String| {
            CodeBlockLine::new().child(div().debug_selector(move || selector.into()).child(text))
        };
        div()
            .w(px(300.))
            .child(
                CodeBlock::new().child(
                    CodeBlockContent::new()
                        .wrap(true)
                        .max_h(px(60.))
                        .child(line("wrapped", "word ".repeat(40)))
                        .child(line("next", "next".to_string())),
                ),
            )
            .into_any_element()
    });
    rerender(cx);
    let wrapped = cx.debug_bounds("wrapped").expect("line was not rendered");
    let next = cx.debug_bounds("next").expect("line was not rendered");
    assert!(
        next.top() >= wrapped.bottom(),
        "wrapped {wrapped:?}, next {next:?}"
    );
}

#[gpui::test]
fn wrapped_block_in_an_open_trace_keeps_the_message_as_high_as_its_parts(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        let row = TraceCollapsible::new()
            .open(true)
            .child(
                TraceCollapsibleTrigger::new()
                    .child(TraceLine::new().child(TraceTitle::new().child("Ran node --version"))),
            )
            .child(
                TraceCollapsibleContent::new().child(
                    CodeBlock::new().child(
                        CodeBlockContent::new()
                            .wrap(true)
                            .max_h(px(256.))
                            .child("v24.18.0"),
                    ),
                ),
            );
        div()
            .flex()
            .justify_center()
            .items_center()
            .w(px(800.))
            .p_10()
            .child(
                div().flex().flex_col().w(px(384.)).gap_4().child(
                    Message::new().child(
                        div()
                            .debug_selector(|| "column".into())
                            .flex()
                            .flex_col()
                            .gap_4()
                            .w_full()
                            .child(
                                div()
                                    .debug_selector(|| "trace".into())
                                    .child(Trace::new().child(row)),
                            )
                            .child(
                                div()
                                    .debug_selector(|| "reply".into())
                                    .child("Node 24 and npm 11 are installed. pnpm is not."),
                            ),
                    ),
                ),
            )
            .into_any_element()
    });
    rerender(cx);
    let mut bounds = |selector| cx.debug_bounds(selector).expect("part was not rendered");
    let (column, trace, reply) = (bounds("column"), bounds("trace"), bounds("reply"));
    assert_eq!(
        column.size.height,
        trace.size.height + px(16.) + reply.size.height,
        "column {column:?}, trace {trace:?}, reply {reply:?}"
    );
}
