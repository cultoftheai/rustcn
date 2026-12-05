//! The pagination and the row selection of the table, as pure functions.

use std::{collections::HashSet, ops::Range};

/// The number of pages that `rows` rows fill, `page_size` per page.
pub fn page_count(rows: usize, page_size: usize) -> usize {
    rows.div_ceil(page_size)
}

/// The indices of the rows shown on `page`, counted from 0.
pub fn page_rows(page: usize, page_size: usize, rows: usize) -> Range<usize> {
    let start = (page * page_size).min(rows);
    start..(start + page_size).min(rows)
}

/// The state of the header checkbox: whether every row of the page is selected, and whether
/// some are.
#[derive(Debug, PartialEq, Eq)]
pub struct PageSelection {
    pub all: bool,
    pub some: bool,
}

impl PageSelection {
    /// The selection of the rows `ids` of a page.
    pub fn of(ids: &[usize], selected: &HashSet<usize>) -> Self {
        let count = ids.iter().filter(|id| selected.contains(id)).count();
        Self {
            all: !ids.is_empty() && count == ids.len(),
            some: count > 0,
        }
    }

    /// Whether the header checkbox shows its indeterminate state.
    pub fn indeterminate(&self) -> bool {
        self.some && !self.all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_count_rounds_up() {
        assert_eq!(page_count(68, 10), 7);
        assert_eq!(page_count(68, 50), 2);
        assert_eq!(page_count(60, 20), 3);
    }

    #[test]
    fn last_page_holds_the_remaining_rows() {
        assert_eq!(page_rows(0, 10, 68), 0..10);
        assert_eq!(page_rows(6, 10, 68), 60..68);
        assert_eq!(page_rows(9, 10, 68), 68..68);
    }

    #[test]
    fn header_checkbox_follows_the_page_rows() {
        let selected = HashSet::from([1, 2]);
        let all = PageSelection::of(&[1, 2], &selected);
        let some = PageSelection::of(&[1, 3], &selected);
        let none = PageSelection::of(&[3, 4], &selected);
        assert_eq!(all, PageSelection { all: true, some: true });
        assert!(!all.indeterminate());
        assert!(some.indeterminate());
        assert_eq!(none, PageSelection { all: false, some: false });
        assert!(!PageSelection::of(&[], &selected).all);
    }
}
