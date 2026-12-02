//! The scroll model of a [`MessageScroller`](super::MessageScroller): pure functions on the
//! rows of a transcript and the scroll position, in content coordinates (`scroll_top` from 0 at
//! the top to the maximum scroll at the bottom).

use gpui::{Pixels, SharedString, px};

use super::{MessageScrollerPosition, MessageScrollerScrollable};

/// The distance to an edge under which the viewport counts as at that edge (shadcn
/// `scrollEdgeThreshold`).
const EDGE_THRESHOLD: Pixels = px(8.);

/// One transcript row as the last layout placed it, in content coordinates.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Row {
    pub(super) key: Option<SharedString>,
    pub(super) anchor: bool,
    pub(super) top: Pixels,
    pub(super) bottom: Pixels,
}

/// How the rows changed between two layouts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RowChange {
    Unchanged,
    /// Rows were added at the end; the value is the index of the first new row.
    Appended(usize),
    /// Rows were added at the start; the value is their count.
    Prepended(usize),
    Other,
}

/// Compares the row keys of the previous layout with the current ones.
pub(super) fn row_change(
    previous: &[Option<SharedString>],
    current: &[Option<SharedString>],
) -> RowChange {
    if previous == current {
        RowChange::Unchanged
    } else if previous.is_empty() || previous.len() >= current.len() {
        RowChange::Other
    } else if current.starts_with(previous) {
        RowChange::Appended(previous.len())
    } else if current.ends_with(previous) {
        RowChange::Prepended(current.len() - previous.len())
    } else {
        RowChange::Other
    }
}

/// The scroll position that puts an anchored row `margin + peek` below the top of the viewport.
pub(super) fn anchor_scroll_top(anchor_top: Pixels, margin: Pixels, peek: Pixels) -> Pixels {
    (anchor_top - margin - peek).max(px(0.))
}

/// The room below the content that lets the viewport scroll down to `target`.
pub(super) fn spacer_height(target: Pixels, viewport: Pixels, content: Pixels) -> Pixels {
    (target + viewport - content).max(px(0.))
}

/// The scroll position of the bottom of the content.
fn end_scroll_top(viewport: Pixels, content: Pixels) -> Pixels {
    (content - viewport).max(px(0.))
}

/// The scroll position a transcript opens at.
pub(super) fn opening_scroll_top(
    position: MessageScrollerPosition,
    rows: &[Row],
    viewport: Pixels,
    content: Pixels,
    margin: Pixels,
    peek: Pixels,
) -> Pixels {
    let end = end_scroll_top(viewport, content);
    match position {
        MessageScrollerPosition::Start => px(0.),
        MessageScrollerPosition::End => end,
        MessageScrollerPosition::LastAnchor => match rows.iter().rev().find(|row| row.anchor) {
            Some(row) if content - row.top + margin + peek > viewport => {
                anchor_scroll_top(row.top, margin, peek).min(end)
            }
            _ => end,
        },
    }
}

/// The scroll position that puts a row `margin` below the top of the viewport.
pub(super) fn message_scroll_top(row_top: Pixels, margin: Pixels, max_scroll: Pixels) -> Pixels {
    (row_top - margin).clamp(px(0.), max_scroll.max(px(0.)))
}

/// The edges the viewport can still scroll toward. The end is never reported while the view
/// follows the content.
pub(super) fn scrollable(
    scroll_top: Pixels,
    max_scroll: Pixels,
    following: bool,
) -> MessageScrollerScrollable {
    MessageScrollerScrollable {
        start: scroll_top > EDGE_THRESHOLD,
        end: !following && max_scroll - scroll_top > EDGE_THRESHOLD,
    }
}

/// Whether the viewport is at the bottom of the content.
pub(super) fn at_end(scroll_top: Pixels, max_scroll: Pixels) -> bool {
    max_scroll - scroll_top <= EDGE_THRESHOLD
}

/// Whether a row intersects the viewport.
fn is_visible(row: &Row, scroll_top: Pixels, viewport: Pixels) -> bool {
    row.top < scroll_top + viewport && row.bottom > scroll_top
}

/// The keys of the rows that intersect the viewport, in order.
pub(super) fn visible_ids(rows: &[Row], scroll_top: Pixels, viewport: Pixels) -> Vec<SharedString> {
    rows.iter()
        .filter(|row| is_visible(row, scroll_top, viewport))
        .filter_map(|row| row.key.clone())
        .collect()
}

/// The key of the last anchored row at or above the reading line, `margin` below the top of the
/// viewport. Without one, the first visible anchored row.
pub(super) fn current_anchor(
    rows: &[Row],
    scroll_top: Pixels,
    margin: Pixels,
    viewport: Pixels,
) -> Option<SharedString> {
    let mut anchors = rows.iter().filter(|row| row.anchor && row.key.is_some());
    let above = anchors.clone().rfind(|row| row.top <= scroll_top + margin);
    above
        .or_else(|| anchors.find(|row| is_visible(row, scroll_top, viewport)))
        .and_then(|row| row.key.clone())
}

/// The scroll position that keeps a row at the place it had in the viewport.
pub(super) fn preserved_scroll_top(
    row_top_before_in_viewport: Pixels,
    row_top_now: Pixels,
) -> Pixels {
    row_top_now - row_top_before_in_viewport
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(keys: &[&'static str]) -> Vec<Option<SharedString>> {
        keys.iter()
            .map(|key| (!key.is_empty()).then(|| SharedString::from(*key)))
            .collect()
    }

    fn row(key: &'static str, anchor: bool, top: f32, bottom: f32) -> Row {
        Row {
            key: (!key.is_empty()).then(|| key.into()),
            anchor,
            top: px(top),
            bottom: px(bottom),
        }
    }

    /// Ten 100px rows; the even ones are anchored.
    fn transcript() -> Vec<Row> {
        const KEYS: [&str; 10] = ["m0", "m1", "m2", "m3", "m4", "m5", "m6", "m7", "m8", "m9"];
        KEYS.iter()
            .enumerate()
            .map(|(ix, key)| row(key, ix % 2 == 0, ix as f32 * 100., ix as f32 * 100. + 100.))
            .collect()
    }

    #[test]
    fn row_change_detects_appends_and_prepends() {
        let before = keys(&["a", "b"]);
        assert_eq!(row_change(&before, &before), RowChange::Unchanged);
        assert_eq!(
            row_change(&before, &keys(&["a", "b", "c"])),
            RowChange::Appended(2)
        );
        assert_eq!(
            row_change(&before, &keys(&["a", "b", ""])),
            RowChange::Appended(2)
        );
        assert_eq!(
            row_change(&before, &keys(&["y", "z", "a", "b"])),
            RowChange::Prepended(2)
        );
        assert_eq!(row_change(&[], &keys(&["a"])), RowChange::Other);
        assert_eq!(row_change(&before, &keys(&["a"])), RowChange::Other);
        assert_eq!(
            row_change(&before, &keys(&["x", "y", "z"])),
            RowChange::Other
        );
    }

    #[test]
    fn anchor_scroll_top_keeps_margin_and_peek() {
        assert_eq!(anchor_scroll_top(px(500.), px(0.), px(64.)), px(436.));
        assert_eq!(anchor_scroll_top(px(500.), px(24.), px(128.)), px(348.));
        assert_eq!(anchor_scroll_top(px(40.), px(0.), px(64.)), px(0.));
    }

    #[test]
    fn spacer_makes_room_for_the_anchor_until_the_reply_fills_the_view() {
        assert_eq!(spacer_height(px(436.), px(300.), px(600.)), px(136.));
        assert_eq!(spacer_height(px(436.), px(300.), px(700.)), px(36.));
        assert_eq!(spacer_height(px(436.), px(300.), px(800.)), px(0.));
    }

    #[test]
    fn opening_scroll_top_of_each_position() {
        let rows = transcript();
        let open =
            |position| opening_scroll_top(position, &rows, px(300.), px(1000.), px(0.), px(64.));
        assert_eq!(open(MessageScrollerPosition::Start), px(0.));
        assert_eq!(open(MessageScrollerPosition::End), px(700.));
        assert_eq!(open(MessageScrollerPosition::LastAnchor), px(700.));
        assert_eq!(
            opening_scroll_top(
                MessageScrollerPosition::End,
                &rows,
                px(2000.),
                px(1000.),
                px(0.),
                px(64.)
            ),
            px(0.)
        );
    }

    #[test]
    fn last_anchor_opens_above_the_last_turn() {
        let mut rows = transcript();
        rows.push(row("m10", false, 1000., 1400.));
        let top = opening_scroll_top(
            MessageScrollerPosition::LastAnchor,
            &rows,
            px(300.),
            px(1400.),
            px(12.),
            px(64.),
        );
        assert_eq!(top, px(800. - 12. - 64.));
    }

    #[test]
    fn last_anchor_falls_back_to_the_end() {
        let plain: Vec<Row> = transcript()
            .into_iter()
            .map(|row| Row {
                anchor: false,
                ..row
            })
            .collect();
        let open = |rows: &[Row]| {
            opening_scroll_top(
                MessageScrollerPosition::LastAnchor,
                rows,
                px(300.),
                px(1000.),
                px(0.),
                px(64.),
            )
        };
        assert_eq!(open(&plain), px(700.));
        assert_eq!(open(&transcript()), px(700.));
    }

    #[test]
    fn message_scroll_top_applies_the_margin() {
        assert_eq!(message_scroll_top(px(500.), px(24.), px(700.)), px(476.));
        assert_eq!(message_scroll_top(px(10.), px(24.), px(700.)), px(0.));
        assert_eq!(message_scroll_top(px(900.), px(24.), px(700.)), px(700.));
    }

    #[test]
    fn scrollable_edges_use_an_8px_threshold() {
        let edges = |start, end| MessageScrollerScrollable { start, end };
        assert_eq!(scrollable(px(0.), px(700.), false), edges(false, true));
        assert_eq!(scrollable(px(8.), px(700.), false), edges(false, true));
        assert_eq!(scrollable(px(9.), px(700.), false), edges(true, true));
        assert_eq!(scrollable(px(692.), px(700.), false), edges(true, false));
        assert_eq!(scrollable(px(691.), px(700.), false), edges(true, true));
        assert_eq!(scrollable(px(300.), px(700.), true), edges(true, false));
        assert!(at_end(px(692.), px(700.)));
        assert!(!at_end(px(691.), px(700.)));
    }

    #[test]
    fn visible_ids_intersect_the_viewport() {
        let mut rows = transcript();
        rows[3].key = None;
        assert_eq!(
            visible_ids(&rows, px(250.), px(300.)),
            vec![SharedString::from("m2"), "m4".into(), "m5".into()]
        );
        assert_eq!(
            visible_ids(&rows, px(0.), px(100.)),
            vec![SharedString::from("m0")]
        );
    }

    #[test]
    fn current_anchor_follows_the_reading_line() {
        let rows = transcript();
        let current = |scroll_top: f32, margin: f32| {
            current_anchor(&rows, px(scroll_top), px(margin), px(300.))
        };
        assert_eq!(current(0., 0.), Some("m0".into()));
        assert_eq!(current(199., 0.), Some("m0".into()));
        assert_eq!(current(200., 0.), Some("m2".into()));
        assert_eq!(current(350., 0.), Some("m2".into()));
        assert_eq!(current(188., 12.), Some("m2".into()));
        let late: Vec<Row> = rows.iter().skip(1).cloned().collect();
        assert_eq!(
            current_anchor(&late, px(0.), px(0.), px(300.)),
            Some("m2".into())
        );
        assert_eq!(current_anchor(&late[2..3], px(0.), px(0.), px(100.)), None);
    }

    #[test]
    fn preserved_scroll_top_keeps_the_row_in_place() {
        assert_eq!(preserved_scroll_top(px(40.), px(540.)), px(500.));
    }
}
