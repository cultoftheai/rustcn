//! Text with links, like the `<a>` elements of a shadcn `FieldDescription`.

use std::ops::Range;

use gpui::{
    Context, HighlightStyle, InteractiveText, IntoElement, Render, StyledText, UnderlineStyle,
    Window, px,
};
use rustcn::prelude::*;

/// A text whose links are underlined and turn primary while hovered. It wraps, and takes its
/// size and color from its parent. The links do not navigate.
pub struct LinkedText {
    text: &'static str,
    links: &'static [Range<usize>],
    hovered: Option<usize>,
}

impl LinkedText {
    /// Creates the text with `links`, the byte ranges of the linked words.
    pub fn new(text: &'static str, links: &'static [Range<usize>]) -> Self {
        Self {
            text,
            links,
            hovered: None,
        }
    }

    /// Keeps the link under the character at `index`, if any.
    fn hover(&mut self, index: Option<usize>, cx: &mut Context<Self>) {
        let hovered =
            index.and_then(|index| self.links.iter().position(|link| link.contains(&index)));
        if hovered != self.hovered {
            self.hovered = hovered;
            cx.notify();
        }
    }

    /// The underline of every link, and the primary color of the hovered one. Only the words
    /// are underlined, not the spaces between them: GPUI continues an underline that wraps at
    /// the left edge of the next line, not under its centered text.
    fn highlights(&self, theme: &Theme) -> Vec<(Range<usize>, HighlightStyle)> {
        self.links
            .iter()
            .enumerate()
            .flat_map(|(ix, link)| {
                let style = link_style(self.hovered == Some(ix), theme);
                words(self.text, link.clone()).map(move |word| (word, style))
            })
            .collect()
    }
}

/// An underlined link, primary while hovered.
fn link_style(hovered: bool, theme: &Theme) -> HighlightStyle {
    HighlightStyle {
        color: hovered.then_some(theme.primary),
        underline: Some(UnderlineStyle {
            thickness: px(1.),
            color: None,
            wavy: false,
        }),
        ..Default::default()
    }
}

/// The byte ranges of the words of `text` in `range`, without the spaces between them.
fn words(text: &str, range: Range<usize>) -> impl Iterator<Item = Range<usize>> {
    let start = range.start;
    text[range].split(' ').scan(start, |next, word| {
        let word_start = *next;
        *next += word.len() + 1;
        Some(word_start..word_start + word.len())
    })
}

impl Render for LinkedText {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let text = StyledText::new(self.text).with_highlights(self.highlights(cx.theme()));
        InteractiveText::new("text", text).on_hover(move |index, _, _, cx| {
            view.update(cx, |this, cx| this.hover(index, cx));
        })
    }
}
