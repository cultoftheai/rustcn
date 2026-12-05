//! Text that wraps to at most a number of lines and ends with an ellipsis when it is cut, like
//! CSS `line-clamp`.

use std::{cell::RefCell, ops::Range, rc::Rc};

use gpui::{
    App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId, InspectorElementId,
    IntoElement, LayoutId, Pixels, SharedString, Size, TextStyle, Window, WrappedLine,
};

const ELLIPSIS: &str = "…";

/// A text in the inherited text style, wrapped to the width of its box and cut to at most
/// `lines` lines. A cut text ends its last line with "…", and every line fits the box.
///
/// GPUI's `line_clamp` with `text_ellipsis` cuts the text to fit `lines` times the width on one
/// line before it wraps it. Wrapping leaves space at the end of each line, so the cut text needs
/// more lines than it may take, and GPUI then lets the last line run past the box. This element
/// wraps first and cuts the last line it keeps.
pub struct ClampedText {
    text: SharedString,
    lines: usize,
    layout: SharedLayout,
}

impl ClampedText {
    /// A text cut to at most `lines` lines, at least one.
    pub fn new(text: impl Into<SharedString>, lines: usize) -> Self {
        Self {
            text: text.into(),
            lines: lines.max(1),
            layout: SharedLayout::default(),
        }
    }
}

/// The lines of a clamped text, shaped at the width of its last measure.
#[derive(Default)]
struct ClampedLayout {
    width: Option<Pixels>,
    lines: Vec<WrappedLine>,
    line_height: Pixels,
}

type SharedLayout = Rc<RefCell<ClampedLayout>>;

impl IntoElement for ClampedText {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for ClampedText {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        _: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        self.layout.replace(ClampedLayout::default());
        let style = window.text_style();
        let (text, lines, measured) = (self.text.clone(), self.lines, self.layout.clone());
        let id = window.request_measured_layout(
            Default::default(),
            move |known, available, window, _| {
                let width = known.width.or(match available.width {
                    AvailableSpace::Definite(width) => Some(width),
                    _ => None,
                });
                let mut layout = measured.borrow_mut();
                if layout.lines.is_empty() || layout.width != width {
                    *layout = shape(&text, lines, width, &style, window);
                }
                size(&layout)
            },
        );
        (id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        _: &mut Window,
        _: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let layout = self.layout.borrow();
        let align = window.text_style().text_align;
        let mut origin = bounds.origin;
        for line in &layout.lines {
            line.paint_background(origin, layout.line_height, align, Some(bounds), window, cx)
                .ok();
            line.paint(origin, layout.line_height, align, Some(bounds), window, cx)
                .ok();
            origin.y += line.size(layout.line_height).height;
        }
    }
}

/// `text` wrapped at `width` and cut to `lines` lines. Without a width it is not wrapped.
fn shape(
    text: &SharedString,
    lines: usize,
    width: Option<Pixels>,
    style: &TextStyle,
    window: &Window,
) -> ClampedLayout {
    let shaped = wrap(text, width, style, window);
    let ranges = line_ranges(&shaped);
    let shaped = match (width, ranges.get(lines - 1)) {
        (Some(width), Some(last)) if ranges.len() > lines => {
            cut(text, last.clone(), lines, width, style, window)
        }
        _ => shaped,
    };
    ClampedLayout {
        width,
        lines: shaped,
        line_height: style.line_height_in_pixels(window.rem_size()),
    }
}

/// The text up to the line `last`, then as much of `last` as fits with the ellipsis on `lines`
/// lines.
fn cut(
    text: &str,
    last: Range<usize>,
    lines: usize,
    width: Pixels,
    style: &TextStyle,
    window: &Window,
) -> Vec<WrappedLine> {
    let mut kept = estimate(&text[last.clone()], width, style, window);
    loop {
        let candidate = format!("{}{}{ELLIPSIS}", &text[..last.start], kept.trim_end());
        let shaped = wrap(&candidate.into(), Some(width), style, window);
        if line_ranges(&shaped).len() <= lines || kept.is_empty() {
            return shaped;
        }
        kept.pop();
    }
}

/// The start of `line` that GPUI expects to fit `width` with the ellipsis after it.
fn estimate(line: &str, width: Pixels, style: &TextStyle, window: &Window) -> String {
    let font_size = style.font_size.to_pixels(window.rem_size());
    let mut wrapper = window.text_system().line_wrapper(style.font(), font_size);
    let mut runs = vec![style.to_run(line.len() + ELLIPSIS.len())];
    let cut = wrapper.truncate_line(
        format!("{line}{ELLIPSIS}").into(),
        width,
        ELLIPSIS,
        &mut runs,
    );
    cut.strip_suffix(ELLIPSIS).unwrap_or(&cut).to_string()
}

/// `text` in `style`, wrapped at `width`.
fn wrap(
    text: &SharedString,
    width: Option<Pixels>,
    style: &TextStyle,
    window: &Window,
) -> Vec<WrappedLine> {
    let font_size = style.font_size.to_pixels(window.rem_size());
    window
        .text_system()
        .shape_text(
            text.clone(),
            font_size,
            &[style.to_run(text.len())],
            width,
            None,
        )
        .map(|lines| lines.into_vec())
        .unwrap_or_default()
}

/// The byte range of every visual line of `lines`, across hard and soft breaks.
fn line_ranges(lines: &[WrappedLine]) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    let mut offset = 0;
    for line in lines {
        let mut start = offset;
        for boundary in &line.wrap_boundaries {
            let end = offset
                + line.unwrapped_layout.runs[boundary.run_ix].glyphs[boundary.glyph_ix].index;
            ranges.push(start..end);
            start = end;
        }
        ranges.push(start..offset + line.len());
        offset += line.len() + 1;
    }
    ranges
}

/// The size of the shaped lines: the widest line by the number of lines.
fn size(layout: &ClampedLayout) -> Size<Pixels> {
    layout
        .lines
        .iter()
        .map(|line| line.size(layout.line_height))
        .fold(Size::default(), |total, line| Size {
            width: total.width.max(line.width).ceil(),
            height: total.height + line.height,
        })
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render, TestAppContext, div, prelude::*, px};

    use super::*;

    const ALERT_DIALOG: &str =
        "A modal dialog that interrupts the user with important content and expects a response.";
    const TOOLTIP: &str = "A popup that displays information related to an element when the \
        element receives keyboard focus or the mouse hovers over it.";
    const SCROLL_AREA: &str = "Visually or semantically separates content.";

    /// A 280px box in Geist at 14px, the description column of the navigation menu demo, that
    /// shows one text clamped to two lines.
    struct Harness {
        text: SharedString,
        layout: Option<SharedLayout>,
    }

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let text = ClampedText::new(self.text.clone(), 2);
            self.layout = Some(text.layout.clone());
            div()
                .w(px(280.))
                .font_family("Geist")
                .text_size(px(14.))
                .line_height(px(20.))
                .child(text)
        }
    }

    /// The visual lines `text` shows in the box, and the width of the widest one.
    fn shown(cx: &mut TestAppContext, text: &'static str) -> Vec<(String, Pixels)> {
        cx.update(crate::init);
        let (view, cx) = cx.add_window_view(|_, _| Harness {
            text: text.into(),
            layout: None,
        });
        cx.run_until_parked();
        cx.update(|_, cx| {
            let harness = view.read(cx);
            let layout = harness.layout.as_ref().expect("text was rendered").borrow();
            layout
                .lines
                .iter()
                .flat_map(|line| {
                    line_ranges(std::slice::from_ref(line))
                        .into_iter()
                        .map(|range| {
                            let shaped = &line.unwrapped_layout;
                            let width =
                                shaped.x_for_index(range.end) - shaped.x_for_index(range.start);
                            (line.text[range].to_string(), width)
                        })
                })
                .collect()
        })
    }

    #[gpui::test]
    fn cut_text_ends_its_last_line_with_an_ellipsis_inside_the_box(cx: &mut TestAppContext) {
        for text in [ALERT_DIALOG, TOOLTIP] {
            let lines = shown(cx, text);
            assert_eq!(lines.len(), 2, "{lines:?}");
            assert!(lines[1].0.ends_with(ELLIPSIS), "{lines:?}");
            assert!(
                lines.iter().all(|(_, width)| *width <= px(280.)),
                "{lines:?}"
            );
        }
    }

    #[gpui::test]
    fn short_text_is_unchanged(cx: &mut TestAppContext) {
        let lines = shown(cx, SCROLL_AREA);
        let text: String = lines.into_iter().map(|(line, _)| line).collect();
        assert_eq!(text, SCROLL_AREA);
    }
}
