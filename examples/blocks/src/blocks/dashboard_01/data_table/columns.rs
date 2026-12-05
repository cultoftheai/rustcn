//! The columns of the table and how they share its width.

use std::collections::HashSet;

use gpui::{Pixels, px};

/// The drag handle column keeps its width (`first:w-8` around a 28px button).
pub const DRAG_WIDTH: Pixels = px(44.);
/// The shares of the free row width of the columns that cannot be hidden. Like an HTML table,
/// every column gets the width of its content, and the space left is shared in proportion to
/// those widths: the shares are the content widths in pixels.
pub const SELECT_SHARE: usize = 24;
pub const HEADER_SHARE: usize = 306;
pub const ACTIONS_SHARE: usize = 48;

/// A column the "Columns" menu can hide.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Column {
    Type,
    Status,
    Target,
    Limit,
    Reviewer,
}

impl Column {
    pub const ALL: [Column; 5] = [
        Column::Type,
        Column::Status,
        Column::Target,
        Column::Limit,
        Column::Reviewer,
    ];

    /// The name in the "Columns" menu: the capitalized column id.
    pub fn label(self) -> &'static str {
        match self {
            Self::Type => "Type",
            Self::Status => "Status",
            Self::Target => "Target",
            Self::Limit => "Limit",
            Self::Reviewer => "Reviewer",
        }
    }

    /// The text of the header cell.
    pub fn title(self) -> &'static str {
        match self {
            Self::Type => "Section Type",
            other => other.label(),
        }
    }

    /// Whether the header cell aligns its text to the right.
    pub fn right_aligned(self) -> bool {
        matches!(self, Self::Target | Self::Limit)
    }

    /// The share of the free row width, the width of the content.
    pub fn share(self) -> usize {
        match self {
            Self::Type => 144,
            Self::Status => 105,
            Self::Target | Self::Limit => 80,
            Self::Reviewer => 168,
        }
    }
}

/// The flex basis of a column: the width of its content. With its share as flex grow, every
/// column gets its content width plus its share of the space left, whatever its padding.
pub fn basis(share: usize) -> Pixels {
    px(share as f32)
}

/// The narrowest the table gets: every visible column at the width of its content. A narrower
/// table scrolls sideways.
pub fn min_width(hidden: &HashSet<Column>) -> Pixels {
    let shares: usize = Column::ALL
        .into_iter()
        .filter(|column| !hidden.contains(column))
        .map(Column::share)
        .sum();
    DRAG_WIDTH + px((SELECT_SHARE + HEADER_SHARE + ACTIONS_SHARE + shares) as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn min_width_drops_hidden_columns() {
        assert_eq!(min_width(&HashSet::new()), px(999.));
        assert_eq!(min_width(&HashSet::from([Column::Reviewer])), px(831.));
    }
}
