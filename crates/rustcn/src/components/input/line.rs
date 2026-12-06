//! The line of an input: shapes the text or the placeholder, scrolls it to keep the caret
//! visible, and paints the selection, the text and the caret, clipped to its bounds.

use std::ops::Range;

use gpui::{
    App, Bounds, ContentMask, ElementId, ElementInputHandler, Entity, GlobalElementId, Hsla,
    InspectorElementId, LayoutId, PaintQuad, Pixels, ShapedLine, SharedString, Style, TextAlign,
    TextRun, UnderlineStyle, Window, fill, point, prelude::*, px, relative, size,
};
use unicode_segmentation::UnicodeSegmentation;

use super::InputState;
use crate::theme::ActiveTheme;

const BULLET: &str = "•";

/// The custom element that draws the text of an [`InputState`].
pub(super) struct Line {
    state: Entity<InputState>,
    placeholder: SharedString,
}

/// What `prepaint` computes for `paint`.
pub(super) struct LinePaint {
    line: ShapedLine,
    scroll: Pixels,
    selection: Option<PaintQuad>,
    caret: Option<PaintQuad>,
}

impl Line {
    pub(super) fn new(state: Entity<InputState>, placeholder: SharedString) -> Self {
        Self { state, placeholder }
    }
}

impl IntoElement for Line {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for Line {
    type RequestLayoutState = ();
    type PrepaintState = LinePaint;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = window.line_height().into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let shown = self.shown(window, cx);
        let line = self.shape(&shown, window, cx);
        let caret_x = line.x_for_index(shown.caret);
        let scroll = scroll_x(
            self.state.read(cx).scroll,
            caret_x,
            line.width,
            bounds.size.width,
        ) - align_offset(
            window.text_style().text_align,
            line.width,
            bounds.size.width,
        );
        self.state.update(cx, |state, _| state.scroll = scroll);
        let origin_x = bounds.left() - scroll;
        let theme = cx.theme();
        let selection = shown.selection.as_ref().map(|range| {
            let left = origin_x + line.x_for_index(range.start);
            let right = origin_x + line.x_for_index(range.end);
            fill(
                Bounds::from_corners(point(left, bounds.top()), point(right, bounds.bottom())),
                theme.selection,
            )
        });
        let caret = shown.show_caret.then(|| {
            fill(
                Bounds::new(
                    point(origin_x + caret_x, bounds.top()),
                    size(px(1.), bounds.size.height),
                ),
                theme.foreground,
            )
        });
        LinePaint {
            line,
            scroll,
            selection,
            caret,
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let state = self.state.read(cx);
        if !state.disabled {
            let handle = state.focus_handle.clone();
            let handler = ElementInputHandler::new(bounds, self.state.clone());
            window.handle_input(&handle, handler, cx);
        }
        let origin = point(bounds.left() - prepaint.scroll, bounds.top());
        let line_height = window.line_height();
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            if let Some(selection) = prepaint.selection.take() {
                window.paint_quad(selection);
            }
            prepaint.line.paint(origin, line_height, window, cx).ok();
            if let Some(caret) = prepaint.caret.take() {
                window.paint_quad(caret);
            }
        });
        let line = prepaint.line.clone();
        self.state.update(cx, |state, _| {
            state.last_bounds = Some(bounds);
            state.last_line = Some(line);
        });
    }
}

/// The shown string and the ranges to draw in it, in byte offsets of the shown string.
struct Shown {
    text: SharedString,
    placeholder: bool,
    caret: usize,
    show_caret: bool,
    selection: Option<Range<usize>>,
    marked: Option<Range<usize>>,
}

impl Line {
    /// What to show: the placeholder or the (masked) text, with the caret, and the selection
    /// and its colors only while focused.
    fn shown(&self, window: &Window, cx: &App) -> Shown {
        let state = self.state.read(cx);
        let text = state.buffer.text();
        let (shown, placeholder) = shown_text(text, &self.placeholder, state.masked);
        let display = |offset| {
            if placeholder {
                0
            } else {
                to_display(text, offset, state.masked)
            }
        };
        let focused = state.focus_handle.is_focused(window);
        let selected = state.buffer.selected();
        let selection = display(selected.start)..display(selected.end);
        Shown {
            text: shown,
            placeholder,
            caret: display(state.buffer.cursor()),
            show_caret: focused && selection.is_empty(),
            selection: (focused && !selection.is_empty()).then_some(selection),
            marked: state
                .buffer
                .marked()
                .map(|range| display(range.start)..display(range.end)),
        }
    }

    fn shape(&self, shown: &Shown, window: &Window, cx: &App) -> ShapedLine {
        let theme = cx.theme();
        let style = window.text_style();
        let base = TextRun {
            len: shown.text.len(),
            font: style.font(),
            color: if shown.placeholder {
                theme.muted_foreground
            } else {
                style.color
            },
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let runs = runs(
            &base,
            shown.selection.clone(),
            theme.selection_foreground,
            shown.marked.clone(),
        );
        let font_size = style.font_size.to_pixels(window.rem_size());
        window
            .text_system()
            .shape_line(shown.text.clone(), font_size, &runs, None)
    }
}

/// The string to show and whether it is the placeholder: the placeholder when `text` is empty,
/// else the text, or one bullet per grapheme when `masked`. The placeholder is never masked.
pub(super) fn shown_text(
    text: &str,
    placeholder: &SharedString,
    masked: bool,
) -> (SharedString, bool) {
    if text.is_empty() {
        (placeholder.clone(), true)
    } else if masked {
        (BULLET.repeat(text.graphemes(true).count()).into(), false)
    } else {
        (SharedString::from(text.to_owned()), false)
    }
}

/// The byte offset in the shown string of the text offset `offset`.
pub(super) fn to_display(text: &str, offset: usize, masked: bool) -> usize {
    if !masked {
        return offset;
    }
    let graphemes = text
        .grapheme_indices(true)
        .take_while(|(ix, _)| *ix < offset)
        .count();
    graphemes * BULLET.len()
}

/// The text offset of the byte offset `display_offset` in the shown string, at most the end of
/// the text.
pub(super) fn from_display(text: &str, display_offset: usize, masked: bool) -> usize {
    if !masked {
        return display_offset.min(text.len());
    }
    text.grapheme_indices(true)
        .nth(display_offset / BULLET.len())
        .map_or(text.len(), |(ix, _)| ix)
}

/// The horizontal scroll that keeps the caret, 1px wide, inside a box of `width`: unchanged
/// while the caret is visible, then clamped so no space is left after the end of the line.
pub(super) fn scroll_x(
    scroll: Pixels,
    caret_x: Pixels,
    line_width: Pixels,
    width: Pixels,
) -> Pixels {
    let caret = px(1.);
    let scroll = if caret_x - scroll > width - caret {
        caret_x - width + caret
    } else if caret_x < scroll {
        caret_x
    } else {
        scroll
    };
    let max = (line_width + caret - width).max(px(0.));
    scroll.clamp(px(0.), max)
}

/// How far a line of `line_width` starts after the left edge of a box of `width`, like CSS
/// `text-align`: the free space left by the line and its 1px caret when right-aligned, half of
/// it when centered, nothing when left-aligned or when the line does not fit.
pub(super) fn align_offset(align: TextAlign, line_width: Pixels, width: Pixels) -> Pixels {
    let free = (width - line_width - px(1.)).max(px(0.));
    match align {
        TextAlign::Left => px(0.),
        TextAlign::Center => free / 2.,
        TextAlign::Right => free,
    }
}

/// The runs of the shown string: `base`, with the selected range in `selection_color` and the
/// marked range underlined.
pub(crate) fn runs(
    base: &TextRun,
    selection: Option<Range<usize>>,
    selection_color: Hsla,
    marked: Option<Range<usize>>,
) -> Vec<TextRun> {
    let mut cuts = vec![0, base.len];
    cuts.extend(
        selection
            .iter()
            .chain(marked.iter())
            .flat_map(|range| [range.start, range.end]),
    );
    cuts.sort_unstable();
    cuts.dedup();
    let covers = |range: &Option<Range<usize>>, start: usize, end: usize| {
        range
            .as_ref()
            .is_some_and(|range| range.start <= start && end <= range.end)
    };
    cuts.windows(2)
        .map(|cut| TextRun {
            len: cut[1] - cut[0],
            color: if covers(&selection, cut[0], cut[1]) {
                selection_color
            } else {
                base.color
            },
            underline: covers(&marked, cut[0], cut[1]).then_some(UnderlineStyle {
                color: Some(base.color),
                thickness: px(1.),
                wavy: false,
            }),
            ..base.clone()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use gpui::{black, font, white};

    use super::*;

    const TEXT: &str = "a👍🏽b";

    #[test]
    fn placeholder_shows_only_when_empty() {
        let placeholder = SharedString::from("Enter text");
        assert_eq!(
            shown_text("", &placeholder, false),
            (placeholder.clone(), true)
        );
        assert_eq!(
            shown_text("", &placeholder, true),
            (placeholder.clone(), true)
        );
        assert_eq!(shown_text("hi", &placeholder, false), ("hi".into(), false));
    }

    #[test]
    fn masked_text_shows_one_bullet_per_grapheme() {
        let (shown, _) = shown_text(TEXT, &SharedString::default(), true);
        assert_eq!(shown, SharedString::from("•••"));
        assert_eq!(to_display(TEXT, 0, true), 0);
        assert_eq!(to_display(TEXT, 1, true), 3);
        assert_eq!(to_display(TEXT, 9, true), 6);
        assert_eq!(to_display(TEXT, TEXT.len(), true), 9);
        assert_eq!(from_display(TEXT, 3, true), 1);
        assert_eq!(from_display(TEXT, 6, true), 9);
        assert_eq!(from_display(TEXT, 9, true), TEXT.len());
        assert_eq!(to_display(TEXT, 9, false), 9);
        assert_eq!(from_display(TEXT, 9, false), 9);
    }

    #[test]
    fn aligned_line_starts_after_the_free_space() {
        let (line, width) = (px(20.), px(61.));
        assert_eq!(align_offset(TextAlign::Left, line, width), px(0.));
        assert_eq!(align_offset(TextAlign::Center, line, width), px(20.));
        assert_eq!(align_offset(TextAlign::Right, line, width), px(40.));
        assert_eq!(align_offset(TextAlign::Right, px(80.), width), px(0.));
    }

    #[test]
    fn scroll_keeps_caret_visible() {
        let (line, width) = (px(300.), px(100.));
        assert_eq!(scroll_x(px(0.), px(50.), line, width), px(0.));
        assert_eq!(scroll_x(px(0.), px(150.), line, width), px(51.));
        assert_eq!(scroll_x(px(51.), px(120.), line, width), px(51.));
        assert_eq!(scroll_x(px(51.), px(20.), line, width), px(20.));
        assert_eq!(scroll_x(px(250.), px(300.), px(300.), width), px(201.));
        assert_eq!(scroll_x(px(150.), px(0.), px(80.), width), px(0.));
        assert_eq!(scroll_x(px(40.), px(80.), px(80.), width), px(0.));
    }

    #[test]
    fn runs_color_the_selection_and_underline_the_marked_text() {
        let base = TextRun {
            len: 5,
            font: font("Geist"),
            color: black(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let runs = runs(&base, Some(1..3), white(), Some(2..4));
        let summary: Vec<_> = runs
            .iter()
            .map(|run| (run.len, run.color == white(), run.underline.is_some()))
            .collect();
        assert_eq!(
            summary,
            vec![
                (1, false, false),
                (1, true, false),
                (1, true, true),
                (1, false, true),
                (1, false, false)
            ]
        );
        assert_eq!(super::runs(&base, None, white(), None).len(), 1);
    }
}
