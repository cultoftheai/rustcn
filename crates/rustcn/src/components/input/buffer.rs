//! The text, selection and marked text of an input or a textarea, edited by grapheme.
//! Offsets are UTF-8 byte offsets of the text.

use std::ops::Range;

use unicode_segmentation::UnicodeSegmentation;

/// The editing state of one line of text: the text, the selected range with the side of its
/// caret, and the range of marked (IME composition) text.
#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub(crate) struct Buffer {
    text: String,
    selected: Range<usize>,
    reversed: bool,
    marked: Option<Range<usize>>,
}

impl Buffer {
    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    pub(crate) fn selected(&self) -> Range<usize> {
        self.selected.clone()
    }

    pub(crate) fn reversed(&self) -> bool {
        self.reversed
    }

    pub(crate) fn marked(&self) -> Option<Range<usize>> {
        self.marked.clone()
    }

    pub(crate) fn selected_text(&self) -> &str {
        &self.text[self.selected.clone()]
    }

    /// The caret: the end of the selection the user moves.
    pub(crate) fn cursor(&self) -> usize {
        if self.reversed {
            self.selected.start
        } else {
            self.selected.end
        }
    }

    /// Replaces the text and puts the caret at its end, without selection or marked text.
    pub(crate) fn set_text(&mut self, text: &str) {
        self.text = text.to_owned();
        self.move_to(self.text.len());
        self.marked = None;
    }

    /// Puts the caret at `offset` and clears the selection.
    pub(crate) fn move_to(&mut self, offset: usize) {
        self.selected = offset..offset;
        self.reversed = false;
    }

    /// Moves the caret to `offset` and keeps the other end of the selection.
    pub(crate) fn select_to(&mut self, offset: usize) {
        if self.reversed {
            self.selected.start = offset;
        } else {
            self.selected.end = offset;
        }
        if self.selected.end < self.selected.start {
            self.reversed = !self.reversed;
            self.selected = self.selected.end..self.selected.start;
        }
    }

    pub(crate) fn left(&mut self) {
        if self.selected.is_empty() {
            self.move_to(self.previous_boundary(self.cursor()));
        } else {
            self.move_to(self.selected.start);
        }
    }

    pub(crate) fn right(&mut self) {
        if self.selected.is_empty() {
            self.move_to(self.next_boundary(self.cursor()));
        } else {
            self.move_to(self.selected.end);
        }
    }

    pub(crate) fn select_left(&mut self) {
        self.select_to(self.previous_boundary(self.cursor()));
    }

    pub(crate) fn select_right(&mut self) {
        self.select_to(self.next_boundary(self.cursor()));
    }

    pub(super) fn home(&mut self) {
        self.move_to(0);
    }

    pub(super) fn end(&mut self) {
        self.move_to(self.text.len());
    }

    pub(super) fn select_to_start(&mut self) {
        self.select_to(0);
    }

    pub(super) fn select_to_end(&mut self) {
        self.select_to(self.text.len());
    }

    pub(crate) fn select_all(&mut self) {
        self.move_to(0);
        self.select_to(self.text.len());
    }

    /// Selects `range`, with the caret at its end.
    pub(crate) fn select_range(&mut self, range: Range<usize>) {
        self.move_to(range.start);
        self.select_to(range.end);
    }

    /// Selects the word, the run of spaces or the punctuation mark at `offset`, like a
    /// double click.
    pub(crate) fn select_word(&mut self, offset: usize) {
        self.select_range(word_at(&self.text, offset));
    }

    /// Removes the selection, or else the grapheme before the caret. Returns whether the text
    /// changed.
    pub(crate) fn backspace(&mut self) -> bool {
        if self.selected.is_empty() {
            self.select_to(self.previous_boundary(self.cursor()));
        }
        self.replace(None, "")
    }

    /// Removes the selection, or else the grapheme after the caret. Returns whether the text
    /// changed.
    pub(crate) fn delete(&mut self) -> bool {
        if self.selected.is_empty() {
            self.select_to(self.next_boundary(self.cursor()));
        }
        self.replace(None, "")
    }

    /// Replaces `range` (or else the marked text, or else the selection) with `text`, puts the
    /// caret after it and ends the composition. Returns whether the text changed.
    pub(crate) fn replace(&mut self, range: Option<Range<usize>>, text: &str) -> bool {
        let range = self.target(range);
        let changed = self.splice(range.clone(), text);
        self.move_to(range.start + text.len());
        self.marked = None;
        changed
    }

    /// Replaces `range` (or else the marked text, or else the selection) with `text` and marks
    /// it as composed text. `selected` is a range inside `text`; without it the caret goes
    /// after `text`. Returns whether the text changed.
    pub(crate) fn replace_and_mark(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
    ) -> bool {
        let range = self.target(range);
        let changed = self.splice(range.clone(), text);
        self.marked = (!text.is_empty()).then(|| range.start..range.start + text.len());
        let selected = selected.unwrap_or(text.len()..text.len());
        self.selected = range.start + selected.start..range.start + selected.end;
        self.reversed = false;
        changed
    }

    /// Ends the composition and keeps its text.
    pub(crate) fn unmark(&mut self) {
        self.marked = None;
    }

    /// The UTF-16 offset of the byte offset `offset`.
    pub(crate) fn offset_to_utf16(&self, offset: usize) -> usize {
        utf8_to_utf16(&self.text, offset)
    }

    /// The byte offset of the UTF-16 offset `offset`.
    pub(super) fn offset_from_utf16(&self, offset: usize) -> usize {
        utf16_to_utf8(&self.text, offset)
    }

    pub(crate) fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    pub(crate) fn range_from_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range.start)..self.offset_from_utf16(range.end)
    }

    fn target(&self, range: Option<Range<usize>>) -> Range<usize> {
        range
            .or_else(|| self.marked.clone())
            .unwrap_or_else(|| self.selected.clone())
    }

    fn splice(&mut self, range: Range<usize>, text: &str) -> bool {
        let changed = self.text[range.clone()] != *text;
        self.text.replace_range(range, text);
        changed
    }

    fn previous_boundary(&self, offset: usize) -> usize {
        self.text
            .grapheme_indices(true)
            .rev()
            .find_map(|(ix, _)| (ix < offset).then_some(ix))
            .unwrap_or(0)
    }

    fn next_boundary(&self, offset: usize) -> usize {
        self.text
            .grapheme_indices(true)
            .find_map(|(ix, _)| (ix > offset).then_some(ix))
            .unwrap_or(self.text.len())
    }
}

/// The word boundary segment of `text` at `offset`. At the boundary between two segments it
/// prefers a word, then the segment after `offset`.
fn word_at(text: &str, offset: usize) -> Range<usize> {
    let segments: Vec<Range<usize>> = text
        .split_word_bound_indices()
        .map(|(ix, segment)| ix..ix + segment.len())
        .collect();
    let after = segments.iter().find(|range| range.contains(&offset));
    let before = segments.iter().find(|range| range.end == offset);
    let is_word = |range: &Range<usize>| text[range.clone()].chars().any(char::is_alphanumeric);
    match (before, after) {
        (Some(before), Some(after)) if is_word(before) && !is_word(after) => before.clone(),
        _ => after.or(before).cloned().unwrap_or(offset..offset),
    }
}

/// The UTF-16 offset of the byte offset `offset` of `text`.
fn utf8_to_utf16(text: &str, offset: usize) -> usize {
    text[..offset.min(text.len())]
        .chars()
        .map(char::len_utf16)
        .sum()
}

/// The byte offset of the UTF-16 offset `offset` of `text`.
pub(crate) fn utf16_to_utf8(text: &str, offset: usize) -> usize {
    let mut utf16 = 0;
    for (ix, ch) in text.char_indices() {
        if utf16 >= offset {
            return ix;
        }
        utf16 += ch.len_utf16();
    }
    text.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "a👍🏽b";
    const THUMB: Range<usize> = 1..9;

    fn buffer(text: &str) -> Buffer {
        let mut buffer = Buffer::default();
        buffer.set_text(text);
        buffer
    }

    #[test]
    fn set_text_puts_the_caret_at_the_end() {
        let mut buffer = buffer("hi");
        buffer.replace_and_mark(None, "x", None);
        buffer.set_text("hello");
        assert_eq!(buffer.text(), "hello");
        assert_eq!(buffer.selected(), 5..5);
        assert_eq!(buffer.marked(), None);
    }

    #[test]
    fn arrows_move_by_grapheme_and_collapse_selection() {
        let mut buffer = buffer(TEXT);
        buffer.left();
        assert_eq!(buffer.cursor(), THUMB.end);
        buffer.left();
        assert_eq!(buffer.cursor(), THUMB.start);
        buffer.right();
        assert_eq!(buffer.cursor(), THUMB.end);
        buffer.home();
        assert_eq!(buffer.cursor(), 0);
        buffer.end();
        assert_eq!(buffer.cursor(), TEXT.len());

        buffer.select_all();
        buffer.left();
        assert_eq!(buffer.selected(), 0..0);
        buffer.select_all();
        buffer.right();
        assert_eq!(buffer.selected(), TEXT.len()..TEXT.len());
    }

    #[test]
    fn shift_arrows_extend_the_selection_from_the_anchor() {
        let mut buffer = buffer(TEXT);
        buffer.select_left();
        buffer.select_left();
        assert_eq!(buffer.selected(), THUMB.start..TEXT.len());
        assert!(buffer.reversed());
        buffer.select_right();
        assert_eq!(buffer.selected(), THUMB.end..TEXT.len());
        buffer.move_to(THUMB.start);
        buffer.select_to_end();
        assert_eq!(buffer.selected_text(), "👍🏽b");
        buffer.move_to(THUMB.end);
        buffer.select_to_start();
        assert_eq!(buffer.selected_text(), "a👍🏽");
        assert_eq!(buffer.cursor(), 0);
    }

    #[test]
    fn backspace_and_delete_remove_one_grapheme_or_the_selection() {
        let mut buffer = buffer(TEXT);
        buffer.move_to(THUMB.end);
        assert!(buffer.backspace());
        assert_eq!((buffer.text(), buffer.cursor()), ("ab", 1));
        assert!(buffer.delete());
        assert_eq!((buffer.text(), buffer.cursor()), ("a", 1));
        assert!(!buffer.delete());

        let mut buffer = self::buffer(TEXT);
        buffer.move_to(0);
        assert!(buffer.delete());
        assert_eq!(buffer.text(), "👍🏽b");
        buffer.select_all();
        assert!(buffer.backspace());
        assert_eq!(buffer.text(), "");
        assert!(!buffer.backspace());
    }

    #[test]
    fn typing_replaces_the_selection() {
        let mut buffer = buffer("hello");
        buffer.select_all();
        assert!(buffer.replace(None, "x"));
        assert_eq!((buffer.text(), buffer.selected()), ("x", 1..1));
    }

    #[test]
    fn marked_text_is_replaced_when_committed() {
        let mut buffer = Buffer::default();
        assert!(buffer.replace_and_mark(None, "ni", None));
        assert_eq!(buffer.marked(), Some(0..2));
        assert_eq!(buffer.selected(), 2..2);
        assert!(buffer.replace(None, "你"));
        assert_eq!(buffer.text(), "你");
        assert_eq!(buffer.marked(), None);
        assert_eq!(buffer.selected(), 3..3);
    }

    #[test]
    fn marked_selection_is_relative_to_the_marked_text() {
        let mut buffer = buffer("ab");
        buffer.move_to(1);
        buffer.replace_and_mark(None, "xyz", Some(1..2));
        assert_eq!(buffer.text(), "axyzb");
        assert_eq!(buffer.marked(), Some(1..4));
        assert_eq!(buffer.selected(), 2..3);
        buffer.unmark();
        assert_eq!(buffer.marked(), None);
    }

    #[test]
    fn select_word_selects_the_segment_at_the_offset() {
        let text = "hello, big world";
        let cases = [
            (0, "hello"),
            (2, "hello"),
            (5, "hello"),
            (6, " "),
            (7, "big"),
            (10, "big"),
            (16, "world"),
        ];
        for (offset, expected) in cases {
            let mut buffer = buffer(text);
            buffer.select_word(offset);
            assert_eq!(buffer.selected_text(), expected, "offset {offset}");
            assert!(!buffer.reversed(), "offset {offset}");
        }
        let mut empty = Buffer::default();
        empty.select_word(0);
        assert_eq!(empty.selected(), 0..0);
    }

    #[test]
    fn utf16_offsets_round_trip() {
        let buffer = buffer(TEXT);
        assert_eq!(buffer.offset_to_utf16(THUMB.end), 5);
        assert_eq!(buffer.offset_from_utf16(5), THUMB.end);
        assert_eq!(buffer.range_to_utf16(&THUMB), 1..5);
        assert_eq!(buffer.range_from_utf16(&(1..5)), THUMB);
        assert_eq!(buffer.offset_from_utf16(99), TEXT.len());
    }
}
