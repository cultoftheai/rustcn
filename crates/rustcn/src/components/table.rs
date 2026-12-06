//! shadcn `<Table>`.

use std::panic::Location;

use gpui::{
    AnyElement, App, Component, Div, ElementId, FontWeight, Hsla, StyleRefinement, Window, div,
    prelude::*, px,
};

use crate::{
    components::checkbox::Checkbox,
    theme::{ActiveTheme, Theme},
};

/// A full-width table: a column of [`TableHeader`], [`TableBody`] and [`TableFooter`]
/// sections in small text, with an optional caption below them.
#[derive(IntoElement, Default)]
pub struct Table {
    caption: Option<AnyElement>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The header of a [`Table`]: rows that all keep their bottom border.
#[derive(IntoElement, Default)]
pub struct TableHeader {
    style: StyleRefinement,
    rows: Vec<TableRow>,
}

/// The body of a [`Table`]: rows separated by borders; the last row has none.
#[derive(IntoElement, Default)]
pub struct TableBody {
    style: StyleRefinement,
    rows: Vec<TableRow>,
}

/// The footer of a [`Table`]: rows on a muted background in medium text, below a border.
#[derive(IntoElement, Default)]
pub struct TableFooter {
    style: StyleRefinement,
    rows: Vec<TableRow>,
}

/// A row of [`TableHead`] or [`TableCell`] children. It turns muted under the mouse.
/// Its id defaults to the call site of [`TableRow::new`].
#[derive(IntoElement)]
pub struct TableRow {
    id: ElementId,
    selected: bool,
    expanded: bool,
    last: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A header cell: 40px high, medium text in the foreground color, on one line. Without a
/// width it takes [`TableHead::col_span`] shares of the free width of its row.
#[derive(IntoElement)]
pub struct TableHead {
    col_span: usize,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A body cell with 8px padding, on one line. Without a width it takes
/// [`TableCell::col_span`] shares of the free width of its row.
#[derive(IntoElement)]
pub struct TableCell {
    col_span: usize,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(
    Table,
    TableHeader,
    TableBody,
    TableFooter,
    TableRow,
    TableHead,
    TableCell
);
impl_parent_element!(Table, TableRow, TableHead, TableCell);

impl Default for TableRow {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Default for TableHead {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for TableCell {
    fn default() -> Self {
        Self::new()
    }
}

impl Table {
    /// Creates an empty table without a caption.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the caption, shown centered below the table in muted text.
    pub fn caption(mut self, caption: impl IntoElement) -> Self {
        self.caption = Some(caption.into_any_element());
        self
    }
}

impl TableHeader {
    /// Creates an empty header.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a row.
    pub fn child(mut self, row: TableRow) -> Self {
        self.rows.push(row);
        self
    }

    /// Adds rows.
    pub fn children(mut self, rows: impl IntoIterator<Item = TableRow>) -> Self {
        self.rows.extend(rows);
        self
    }

    fn rows(self) -> Vec<TableRow> {
        self.rows
    }
}

impl TableBody {
    /// Creates an empty body.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a row.
    pub fn child(mut self, row: TableRow) -> Self {
        self.rows.push(row);
        self
    }

    /// Adds rows.
    pub fn children(mut self, rows: impl IntoIterator<Item = TableRow>) -> Self {
        self.rows.extend(rows);
        self
    }

    fn rows(self) -> Vec<TableRow> {
        mark_last(self.rows)
    }
}

impl TableFooter {
    /// Creates an empty footer.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a row.
    pub fn child(mut self, row: TableRow) -> Self {
        self.rows.push(row);
        self
    }

    /// Adds rows.
    pub fn children(mut self, rows: impl IntoIterator<Item = TableRow>) -> Self {
        self.rows.extend(rows);
        self
    }

    fn rows(self) -> Vec<TableRow> {
        mark_last(self.rows)
    }
}

impl TableRow {
    /// Creates an empty row, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            selected: false,
            expanded: false,
            last: false,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Marks the row as selected: a muted background.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Marks the row as holding an expanded element, such as an open menu: a muted
    /// background at 50%.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }
}

impl TableHead {
    /// Creates an empty header cell that spans one share of its row.
    pub fn new() -> Self {
        Self {
            col_span: 1,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Sets the number of shares of the row the header cell takes. 0 counts as 1.
    pub fn col_span(mut self, span: usize) -> Self {
        self.col_span = span.max(1);
        self
    }
}

impl TableCell {
    /// Creates an empty cell that spans one share of its row.
    pub fn new() -> Self {
        Self {
            col_span: 1,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Sets the number of shares of the row the cell takes. 0 counts as 1.
    pub fn col_span(mut self, span: usize) -> Self {
        self.col_span = span.max(1);
        self
    }
}

impl RenderOnce for Table {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let caption = self.caption.map(|caption| caption_element(theme, caption));
        let mut root = div()
            .relative()
            .w_full()
            .flex()
            .flex_col()
            .text_size(theme.text_sm)
            .line_height(px(20.));
        root.style().refine(&self.style);
        root.children(self.children).children(caption)
    }
}

impl RenderOnce for TableHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut root = section();
        root.style().refine(&self.style);
        root.children(self.rows())
    }
}

impl RenderOnce for TableBody {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut root = section();
        root.style().refine(&self.style);
        root.children(self.rows())
    }
}

impl RenderOnce for TableFooter {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let mut root = section()
            .bg(theme.muted.opacity(0.5))
            .border_t_1()
            .border_color(theme.border)
            .font_weight(FontWeight::MEDIUM);
        root.style().refine(&self.style);
        root.children(self.rows())
    }
}

impl RenderOnce for TableRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let hover = theme.muted.opacity(0.5);
        let mut root = div()
            .id(self.id)
            .w_full()
            .flex()
            .items_center()
            .border_color(theme.border)
            .when(!self.last, |row| row.border_b_1());
        root = match row_background(self.selected, self.expanded, theme) {
            Some(background) => root.bg(background),
            None => root.hover(move |style| style.bg(hover)),
        };
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

impl RenderOnce for TableHead {
    fn render(mut self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let checkbox = has_checkbox(&mut self.children);
        let head = div()
            .flex()
            .items_center()
            .h(px(40.))
            .px_2()
            .text_color(theme.foreground)
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .overflow_hidden();
        let mut root =
            cell_sizing(head, &self.style, self.col_span).when(checkbox, |head| head.pr_0());
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

impl RenderOnce for TableCell {
    fn render(mut self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let checkbox = has_checkbox(&mut self.children);
        let cell = div()
            .flex()
            .items_center()
            .p_2()
            .whitespace_nowrap()
            .overflow_hidden();
        let mut root =
            cell_sizing(cell, &self.style, self.col_span).when(checkbox, |cell| cell.pr_0());
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

/// Whether one of the children is a [`Checkbox`]: the cell drops its right padding
/// (`[&:has([role=checkbox])]:pr-0`).
fn has_checkbox(children: &mut [AnyElement]) -> bool {
    children
        .iter_mut()
        .any(|child| child.downcast_mut::<Component<Checkbox>>().is_some())
}

/// A full-width column that holds the rows of a section.
fn section() -> Div {
    div().w_full().flex().flex_col()
}

fn caption_element(theme: &Theme, caption: AnyElement) -> Div {
    div()
        .w_full()
        .flex()
        .justify_center()
        .mt_4()
        .text_size(theme.text_sm)
        .text_color(theme.muted_foreground)
        .child(caption)
}

/// The background of a row: muted when selected, muted at 50% when it holds an expanded
/// element, none otherwise. Selected wins over expanded.
fn row_background(selected: bool, expanded: bool, theme: &Theme) -> Option<Hsla> {
    if selected {
        Some(theme.muted)
    } else if expanded {
        Some(theme.muted.opacity(0.5))
    } else {
        None
    }
}

/// Marks the last row, which then draws no bottom border.
fn mark_last(mut rows: Vec<TableRow>) -> Vec<TableRow> {
    if let Some(row) = rows.last_mut() {
        row.last = true;
    }
    rows
}

/// A cell whose style sets a width keeps it; any other cell takes `span` shares of the
/// free width of its row.
fn cell_sizing(cell: Div, style: &StyleRefinement, span: usize) -> Div {
    if style.size.width.is_some() {
        return cell.flex_none();
    }
    let mut cell = cell.flex_basis(px(0.)).min_w_0();
    cell.style().flex_grow = Some(span as f32);
    cell
}

#[cfg(test)]
mod tests {
    use super::*;

    fn three_rows() -> [TableRow; 3] {
        [TableRow::new(), TableRow::new(), TableRow::new()]
    }

    fn last_flags(rows: Vec<TableRow>) -> Vec<bool> {
        rows.iter().map(|row| row.last).collect()
    }

    #[test]
    fn setters_store_values() {
        let table = Table::new()
            .caption("A list of your recent invoices.")
            .child(TableHeader::new())
            .child(TableBody::new());
        let header = TableHeader::new()
            .child(TableRow::new())
            .children([TableRow::new()]);
        let body = TableBody::new().children(three_rows());
        let footer = TableFooter::new().child(TableRow::new());
        let row = TableRow::new()
            .selected(true)
            .expanded(true)
            .child(TableHead::new().child("Invoice"))
            .child(TableCell::new());
        let cell = TableCell::new().col_span(3).child("Total");
        assert!(table.caption.is_some());
        assert_eq!(table.children.len(), 2);
        assert_eq!(header.rows.len(), 2);
        assert_eq!(body.rows.len(), 3);
        assert_eq!(footer.rows.len(), 1);
        assert!(row.selected);
        assert!(row.expanded);
        assert_eq!(row.children.len(), 2);
        assert_eq!(cell.col_span, 3);
        assert_eq!(cell.children.len(), 1);
        assert_eq!(TableCell::new().col_span, 1);
        assert_eq!(TableCell::new().col_span(0).col_span, 1);
        assert_eq!(TableHead::new().col_span, 1);
        assert_eq!(TableHead::new().col_span(2).col_span, 2);
        assert_eq!(TableHead::new().col_span(0).col_span, 1);
    }

    #[test]
    fn row_id_defaults_to_call_site() {
        let first = TableRow::new();
        let second = TableRow::new();
        assert_ne!(first.id, second.id);
        assert_eq!(
            TableRow::new().id("invoice").id,
            ElementId::Name("invoice".into())
        );
    }

    #[test]
    fn only_body_and_footer_drop_the_last_border() {
        let header = TableHeader::new().children(three_rows()).rows();
        let body = TableBody::new().children(three_rows()).rows();
        let footer = TableFooter::new().children(three_rows()).rows();
        assert_eq!(last_flags(header), [false, false, false]);
        assert_eq!(last_flags(body), [false, false, true]);
        assert_eq!(last_flags(footer), [false, false, true]);
    }

    #[gpui::test]
    fn has_checkbox_detects_checkbox_children(cx: &mut gpui::TestAppContext) {
        cx.update(|_| {
            assert!(has_checkbox(&mut [Checkbox::new().into_any_element()]));
            assert!(!has_checkbox(&mut ["Name".into_any_element()]));
        });
    }

    #[test]
    fn row_background_uses_theme_tokens() {
        let theme = Theme::light();
        let cases = [
            (false, false, None),
            (true, false, Some(theme.muted)),
            (false, true, Some(theme.muted.opacity(0.5))),
            (true, true, Some(theme.muted)),
        ];
        for (selected, expanded, background) in cases {
            assert_eq!(
                row_background(selected, expanded, &theme),
                background,
                "selected {selected}, expanded {expanded}"
            );
        }
    }
}
