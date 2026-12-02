//! The editing rules of an [`InputOtp`](super::InputOtp) code: one character per slot, and
//! the caret always after the last character.

use super::InputOtpPattern;

/// The value after typing or pasting `text`, or `None` when nothing changes. A text with a
/// character that `pattern` refuses is refused as a whole. Typing into a full code replaces
/// its last character, and the result is cut to `max_length` characters.
pub(super) fn insert(
    value: &str,
    text: &str,
    max_length: usize,
    pattern: InputOtpPattern,
) -> Option<String> {
    if max_length == 0 || text.is_empty() || !text.chars().all(|ch| pattern.accepts(ch)) {
        return None;
    }
    let kept = value.chars().count().min(max_length - 1);
    let next: String = value
        .chars()
        .take(kept)
        .chain(text.chars())
        .take(max_length)
        .collect();
    (next != value).then_some(next)
}

/// The value without its last character, or `None` when it is empty.
pub(super) fn backspace(value: &str) -> Option<String> {
    let mut chars = value.chars();
    chars.next_back()?;
    Some(chars.as_str().to_owned())
}

/// The slot of the next character: the last slot when the code is full.
pub(super) fn active_slot(len: usize, max_length: usize) -> Option<usize> {
    max_length.checked_sub(1).map(|last| len.min(last))
}

/// Whether the slot `index` shows the caret: it is the active slot and it is empty.
pub(super) fn shows_caret(index: usize, len: usize, active: Option<usize>) -> bool {
    active == Some(index) && index >= len
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_appends_and_stops_at_max_length() {
        let any = InputOtpPattern::Any;
        assert_eq!(insert("", "1", 6, any).as_deref(), Some("1"));
        assert_eq!(insert("12", "34", 6, any).as_deref(), Some("1234"));
        assert_eq!(insert("", "12345", 4, any).as_deref(), Some("1234"));
        assert_eq!(insert("1", "", 6, any), None);
        assert_eq!(insert("", "1", 0, any), None);
    }

    #[test]
    fn insert_replaces_the_last_character_of_a_full_code() {
        let any = InputOtpPattern::Any;
        assert_eq!(insert("123456", "7", 6, any).as_deref(), Some("123457"));
        assert_eq!(insert("123456", "6", 6, any), None);
        assert_eq!(insert("1234", "98", 4, any).as_deref(), Some("1239"));
    }

    #[test]
    fn insert_refuses_text_with_a_refused_character() {
        let digits = InputOtpPattern::Digits;
        assert_eq!(insert("1", "a", 6, digits), None);
        assert_eq!(insert("1", "2a3", 6, digits), None);
        assert_eq!(insert("1", "23", 6, digits).as_deref(), Some("123"));
    }

    #[test]
    fn backspace_removes_the_last_char() {
        assert_eq!(backspace("123").as_deref(), Some("12"));
        assert_eq!(backspace("é").as_deref(), Some(""));
        assert_eq!(backspace(""), None);
    }

    #[test]
    fn active_slot_follows_the_value_length() {
        assert_eq!(active_slot(0, 6), Some(0));
        assert_eq!(active_slot(3, 6), Some(3));
        assert_eq!(active_slot(6, 6), Some(5));
        assert_eq!(active_slot(0, 0), None);
    }

    #[test]
    fn caret_shows_only_in_the_empty_active_slot() {
        assert!(shows_caret(2, 2, Some(2)));
        assert!(!shows_caret(1, 2, Some(2)));
        assert!(!shows_caret(5, 6, Some(5)));
        assert!(!shows_caret(0, 0, None));
    }
}
