//! The lines of a textarea: shapes the wrapped text or placeholder, sizes the textarea to
//! them, scrolls them inside a textarea capped by a max height, and paints the selection, the
//! text, the marked text underline and the caret, clipped to its bounds.

use std::ops::Range;

use gpui::{
    App, AvailableSpace, Bounds, ContentMask, ElementId, ElementInputHandler, Entity,
    GlobalElementId, InspectorElementId, LayoutId, PaintQuad, Pixels, Point, SharedString, Style,
    TextAlign, TextRun, Window, WrappedLine, fill, point, prelude::*, px, relative, size,
};

use super::TextareaState;
use crate::{components::input::line::runs, theme::ActiveTheme};

/// The custom element that draws the text of a [`TextareaState`]. Its height follows the
/// wrapped rows. Its width never follows the text: GPUI caches the height of a box measured
/// without a width under the width that box is clamped to, so a textarea measured at the
/// width of its unwrapped text and clamped by a max width would keep the height of the
/// unwrapped text.
pub(super) struct Lines {
    state: Entity<TextareaState>,
    placeholder: SharedString,
}

/// What `prepaint` computes for `paint`.
pub(super) struct LinesPaint {
    lines: Vec<WrappedLine>,
    origin: Point<Pixels>,
    scroll: Pixels,
    selection: Vec<PaintQuad>,
    caret: Option<PaintQuad>,
}

/// The shown string, its runs, and the caret and selection in byte offsets of it.
pub(super) struct Shown {
    text: SharedString,
    runs: Vec<TextRun>,
    font_size: Pixels,
    caret: usize,
    show_caret: bool,
    selection: Option<Range<usize>>,
}

impl Lines {
    pub(super) fn new(state: Entity<TextareaState>, placeholder: SharedString) -> Self {
        Self { state, placeholder }
    }
}

impl IntoElement for Lines {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for Lines {
    type RequestLayoutState = Shown;
    type PrepaintState = LinesPaint;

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
        let shown = self.shown(window, cx);
        let (text, runs, font_size) = (shown.text.clone(), shown.runs.clone(), shown.font_size);
        let line_height = window.line_height();
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.flex_grow = 1.;
        style.min_size.height = px(0.).into();
        let layout_id =
            window.request_measured_layout(style, move |known, available, window, _| {
                let width = known.width.or(match available.width {
                    AvailableSpace::Definite(width) => Some(width),
                    _ => None,
                });
                let lines = shape(&text, &runs, font_size, width, window);
                size(width.unwrap_or_default(), height(&lines, line_height))
            });
        (layout_id, shown)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        shown: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let line_height = window.line_height();
        let lines = shape(
            &shown.text,
            &shown.runs,
            shown.font_size,
            Some(bounds.size.width),
            window,
        );
        let scroll = self.scroll(&lines, line_height, shown.caret, bounds.size.height, cx);
        let origin = bounds.origin - point(px(0.), scroll);
        let theme = cx.theme();
        let selection = shown
            .selection
            .clone()
            .map(|range| selection_bounds(&lines, line_height, range))
            .unwrap_or_default()
            .into_iter()
            .map(|quad| fill(quad + origin, theme.selection))
            .collect();
        let caret = shown
            .show_caret
            .then(|| point_in_lines(&lines, line_height, shown.caret))
            .flatten()
            .map(|caret| {
                fill(
                    Bounds::new(origin + caret, size(px(1.), line_height)),
                    theme.foreground,
                )
            });
        LinesPaint {
            lines,
            origin,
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
        let line_height = window.line_height();
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            for quad in prepaint.selection.drain(..) {
                window.paint_quad(quad);
            }
            let mut origin = prepaint.origin;
            for line in &prepaint.lines {
                line.paint(origin, line_height, TextAlign::Left, None, window, cx)
                    .ok();
                origin.y += line.size(line_height).height;
            }
            if let Some(caret) = prepaint.caret.take() {
                window.paint_quad(caret);
            }
        });
        let lines = prepaint.lines.clone();
        let (origin, scroll) = (prepaint.origin, prepaint.scroll);
        self.state.update(cx, |state, _| {
            state.last_bounds = Some(Bounds::new(origin, bounds.size));
            state.scroll = scroll;
            state.reveal_caret = false;
            state.last_lines = lines;
            state.last_line_height = line_height;
        });
    }
}

impl Lines {
    /// What to show: the placeholder or the text with its runs, the caret, and the selection
    /// only while focused. Every offset is 0 while the placeholder shows.
    fn shown(&self, window: &Window, cx: &App) -> Shown {
        let state = self.state.read(cx);
        let (text, placeholder) = shown_text(state.buffer.text(), &self.placeholder);
        let offset = |offset: usize| if placeholder { 0 } else { offset };
        let focused = state.focus_handle.is_focused(window);
        let selected = state.buffer.selected();
        let selection = offset(selected.start)..offset(selected.end);
        let marked = state
            .buffer
            .marked()
            .map(|range| offset(range.start)..offset(range.end));
        let selection = (focused && !selection.is_empty()).then_some(selection);
        let theme = cx.theme();
        let style = window.text_style();
        let base = TextRun {
            len: text.len(),
            font: style.font(),
            color: if placeholder {
                theme.muted_foreground
            } else {
                style.color
            },
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        Shown {
            runs: runs(&base, selection.clone(), theme.selection_foreground, marked),
            text,
            font_size: style.font_size.to_pixels(window.rem_size()),
            caret: offset(state.buffer.cursor()),
            show_caret: focused && selection.is_none(),
            selection,
        }
    }

    /// The scroll offset of this frame: the last one, moved to show the caret at `caret`
    /// after it moved, inside a box `visible` high.
    fn scroll(
        &self,
        lines: &[WrappedLine],
        line_height: Pixels,
        caret: usize,
        visible: Pixels,
        cx: &App,
    ) -> Pixels {
        let state = self.state.read(cx);
        let caret_row = state
            .reveal_caret
            .then(|| point_in_lines(lines, line_height, caret))
            .flatten()
            .map(|caret| caret.y..caret.y + line_height);
        scroll_offset(state.scroll, caret_row, height(lines, line_height), visible)
    }
}

/// The scroll offset of rows `content` high in a box `visible` high: `scroll`, moved just
/// enough to show `caret_row` when it is given, and kept between 0 and the overflow.
fn scroll_offset(
    scroll: Pixels,
    caret_row: Option<Range<Pixels>>,
    content: Pixels,
    visible: Pixels,
) -> Pixels {
    let scroll = match caret_row {
        Some(row) if row.start < scroll => row.start,
        Some(row) if row.end > scroll + visible => row.end - visible,
        _ => scroll,
    };
    scroll.clamp(px(0.), (content - visible).max(px(0.)))
}

/// Shapes `text` into one wrapped line per logical line, wrapped at `width` when it is known.
fn shape(
    text: &SharedString,
    runs: &[TextRun],
    font_size: Pixels,
    width: Option<Pixels>,
    window: &Window,
) -> Vec<WrappedLine> {
    window
        .text_system()
        .shape_text(text.clone(), font_size, runs, width, None)
        .map(|lines| lines.into_vec())
        .unwrap_or_default()
}

/// The height of every row of `lines`.
fn height(lines: &[WrappedLine], line_height: Pixels) -> Pixels {
    lines
        .iter()
        .map(|line| line.size(line_height).height)
        .fold(px(0.), |sum, height| sum + height)
}

/// The string to show and whether it is the placeholder: the placeholder when `text` is empty,
/// else the text.
pub(super) fn shown_text(text: &str, placeholder: &SharedString) -> (SharedString, bool) {
    if text.is_empty() {
        (placeholder.clone(), true)
    } else {
        (SharedString::from(text.to_owned()), false)
    }
}

/// The offset after the last new line before `offset`, else 0.
pub(super) fn line_start(text: &str, offset: usize) -> usize {
    text[..offset].rfind('\n').map_or(0, |ix| ix + 1)
}

/// The offset of the first new line at or after `offset`, else the length of `text`.
pub(super) fn line_end(text: &str, offset: usize) -> usize {
    text[offset..]
        .find('\n')
        .map_or(text.len(), |ix| offset + ix)
}

/// The logical line of the text offset `offset` and the offset inside it, given the length of
/// every line. An offset at a new line belongs to the line that the new line ends.
pub(super) fn locate(line_lens: &[usize], offset: usize) -> (usize, usize) {
    let mut start = 0;
    for (ix, len) in line_lens.iter().enumerate() {
        if offset <= start + len {
            return (ix, offset - start);
        }
        start += len + 1;
    }
    let last = line_lens.len().saturating_sub(1);
    (last, line_lens.last().copied().unwrap_or(0))
}

/// The point of the top of the caret at the text offset `offset`, relative to the top left
/// corner of the lines.
pub(super) fn point_in_lines(
    lines: &[WrappedLine],
    line_height: Pixels,
    offset: usize,
) -> Option<Point<Pixels>> {
    let lens: Vec<usize> = lines.iter().map(WrappedLine::len).collect();
    let (ix, local) = locate(&lens, offset);
    let top = height(&lines[..ix.min(lines.len())], line_height);
    let position = lines.get(ix)?.position_for_index(local, line_height)?;
    Some(point(position.x, top + position.y))
}

/// The text offset of the character boundary nearest to `point`, relative to the top left
/// corner of the lines, on the row under it: the first row above the lines, the last below.
pub(super) fn offset_in_lines(
    lines: &[WrappedLine],
    line_height: Pixels,
    point: Point<Pixels>,
) -> usize {
    let (mut start, mut top) = (0, px(0.));
    for (ix, line) in lines.iter().enumerate() {
        let line_size = line.size(line_height).height;
        if point.y < top + line_size || ix + 1 == lines.len() {
            let y = (point.y - top).clamp(px(0.), line_size - px(1.));
            let position = gpui::point(point.x, y);
            return match line.closest_index_for_position(position, line_height) {
                Ok(index) | Err(index) => start + index,
            };
        }
        start += line.len() + 1;
        top += line_size;
    }
    0
}

/// One rectangle per row that the selection `range` covers, relative to the top left corner
/// of the lines, from the x of its start to the x of its end on that row.
fn selection_bounds(
    lines: &[WrappedLine],
    line_height: Pixels,
    range: Range<usize>,
) -> Vec<Bounds<Pixels>> {
    let (mut bounds, mut start, mut top) = (Vec::new(), 0, px(0.));
    for line in lines {
        let clamp = |offset: usize| offset.saturating_sub(start).min(line.len());
        let local = clamp(range.start)..clamp(range.end);
        for (row, row_range) in rows(line).into_iter().enumerate() {
            let (from, to) = (
                local.start.max(row_range.start),
                local.end.min(row_range.end),
            );
            if from < to {
                let layout = &line.unwrapped_layout;
                let row_x = layout.x_for_index(row_range.start);
                let y = top + line_height * row as f32;
                bounds.push(Bounds::from_corners(
                    point(layout.x_for_index(from) - row_x, y),
                    point(layout.x_for_index(to) - row_x, y + line_height),
                ));
            }
        }
        start += line.len() + 1;
        top += line.size(line_height).height;
    }
    bounds
}

/// The byte range of every visual row of a wrapped line.
fn rows(line: &WrappedLine) -> Vec<Range<usize>> {
    let layout = &line.unwrapped_layout;
    let breaks: Vec<usize> = line
        .wrap_boundaries()
        .iter()
        .map(|boundary| layout.runs[boundary.run_ix].glyphs[boundary.glyph_ix].index)
        .collect();
    let starts = std::iter::once(0).chain(breaks.iter().copied());
    let ends = breaks.iter().copied().chain(std::iter::once(line.len()));
    starts.zip(ends).map(|(start, end)| start..end).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholder_shows_only_when_empty() {
        let placeholder = SharedString::from("Type your message here.");
        assert_eq!(shown_text("", &placeholder), (placeholder.clone(), true));
        assert_eq!(shown_text("hi", &placeholder), ("hi".into(), false));
    }

    #[test]
    fn line_start_and_end_stop_at_new_lines() {
        let text = "ab\ncd\n";
        assert_eq!(line_start(text, 4), 3);
        assert_eq!(line_start(text, 2), 0);
        assert_eq!(line_start(text, 6), 6);
        assert_eq!(line_end(text, 3), 5);
        assert_eq!(line_end(text, 0), 2);
        assert_eq!(line_end(text, 6), 6);
    }

    #[test]
    fn scroll_offset_shows_the_caret_row_and_stays_in_the_overflow() {
        let row = |top: f32| Some(px(top)..px(top + 20.));
        let cases = [
            (0., None, 100., 60., 0.),
            (30., None, 100., 60., 30.),
            (90., None, 100., 60., 40.),
            (10., None, 40., 60., 0.),
            (0., row(80.), 100., 60., 40.),
            (40., row(0.), 100., 60., 0.),
            (20., row(40.), 100., 60., 20.),
            (20., row(60.), 100., 60., 20.),
        ];
        for (scroll, caret_row, content, visible, expected) in cases {
            assert_eq!(
                scroll_offset(px(scroll), caret_row.clone(), px(content), px(visible)),
                px(expected),
                "scroll {scroll}, caret {caret_row:?}"
            );
        }
    }

    #[test]
    fn locate_finds_the_line_of_an_offset() {
        let lens = [2, 0, 3];
        assert_eq!(locate(&lens, 0), (0, 0));
        assert_eq!(locate(&lens, 2), (0, 2));
        assert_eq!(locate(&lens, 3), (1, 0));
        assert_eq!(locate(&lens, 4), (2, 0));
        assert_eq!(locate(&lens, 7), (2, 3));
    }
}
