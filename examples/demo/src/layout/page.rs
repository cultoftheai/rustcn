//! The middle column: the page title, its blocks and the previous / next links.

use gpui::{
    AnyElement, App, Context, Div, Font, FontWeight, Hsla, IntoElement, Pixels, SharedString,
    Stateful, StyledText, TextRun, Window, div, prelude::*, px, relative,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use super::code::code_background;
use crate::docs::Docs;
use crate::model::{Block, Group, Span, Table};

const CONTENT_WIDTH: f32 = 640.;

impl Docs {
    /// The scrolling column. Its children are the page header, one child per block and the
    /// pager, so block `ix` is the scroll handle's item `ix + 1`.
    pub(crate) fn render_content(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let header = self.render_page_header(cx);
        let mut blocks = Vec::new();
        for (ix, block) in self.page().blocks.iter().enumerate() {
            let previous = ix
                .checked_sub(1)
                .map(|previous| &self.page().blocks[previous]);
            let spacing = top_spacing(block, previous);
            let content = self.render_block(ix, block, window, cx);
            blocks.push(column().pt(spacing).child(content));
        }
        let pager = self.render_pager(cx);
        markup! {
            <div
                id="content"
                flex_1
                min_w_0
                h_full
                overflow_y_scroll
                track_scroll={&self.scroll}
                on_scroll_wheel={cx.listener(|this, _, _, cx| this.forget_selected_heading(cx))}
                flex
                flex_col
                items_center
                px_8
            >
                {header}
                {..blocks}
                {pager}
            </div>
        }
    }

    fn render_page_header(&self, cx: &Context<Self>) -> Div {
        let page = self.page();
        let previous = self.current.checked_sub(1);
        let next = (self.current + 1 < self.pages.len()).then_some(self.current + 1);
        markup! {
            <div flex flex_col gap_2 pt_12 w_full max_w={px(CONTENT_WIDTH)}>
                <div flex items_center justify_between>
                    <div text_size={px(30.)} font_weight={FontWeight::SEMIBOLD}>{page.title.clone()}</div>
                    <div flex gap_2>
                        {self.render_arrow("←", previous, cx)}
                        {self.render_arrow("→", next, cx)}
                    </div>
                </div>
                <div text_base max_w={relative(0.8)} text_color={cx.theme().muted_foreground}>
                    {page.description.clone()}
                </div>
            </div>
        }
    }

    /// An arrow button opening the page at `target`, disabled when there is no such page so
    /// that both arrows keep their place.
    fn render_arrow(
        &self,
        label: &'static str,
        target: Option<usize>,
        cx: &Context<Self>,
    ) -> Button {
        markup! {
            <Button
                id={label}
                variant={ButtonVariant::Secondary}
                size={ButtonSize::Icon}
                w={px(28.)}
                h={px(28.)}
                disabled={target.is_none()}
                on_click={cx.listener(move |this, _, _, cx| {
                    if let Some(ix) = target {
                        this.open(ix, cx);
                    }
                })}
            >
                {label}
            </Button>
        }
    }

    fn render_block(
        &self,
        ix: usize,
        block: &Block,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match block {
            Block::Heading(title) => heading(title.clone()).into_any_element(),
            Block::Text(spans) => paragraph(spans, window, cx).into_any_element(),
            Block::List(items) => list(items, window, cx).into_any_element(),
            Block::Callout { title, text } => {
                callout(title.clone(), text, window, cx).into_any_element()
            }
            Block::Code(code) => self
                .render_code_block(ix, code.clone(), cx)
                .into_any_element(),
            Block::Preview(example, layout) => self
                .render_preview(ix, example, *layout, window, cx)
                .into_any_element(),
            Block::Table(table) => render_table(table, cx).into_any_element(),
            Block::ComponentsList => self.render_components_list(cx).into_any_element(),
        }
    }

    fn render_components_list(&self, cx: &Context<Self>) -> Div {
        let components = self
            .pages
            .iter()
            .enumerate()
            .filter(|(_, page)| page.group == Group::Components);
        markup! {
            <div flex flex_wrap w_full>
                for (ix, page) in components {
                    <div
                        id={("component-link", ix)}
                        w={relative(1. / 3.)}
                        py_2
                        text_lg
                        font_weight={FontWeight::MEDIUM}
                        cursor_pointer
                        hover={|style| style.underline()}
                        on_click={cx.listener(move |this, _, _, cx| this.open(ix, cx))}
                    >
                        {page.title.clone()}
                    </div>
                }
            </div>
        }
    }

    fn render_pager(&self, cx: &Context<Self>) -> Div {
        let previous = self.current.checked_sub(1);
        let next = (self.current + 1 < self.pages.len()).then_some(self.current + 1);
        markup! {
            <div flex flex_none items_center gap_2 h_16 mt_12 mb_8 w_full max_w={px(CONTENT_WIDTH)}>
                if let Some(ix) = previous {
                    <Button
                        variant={ButtonVariant::Secondary}
                        size={ButtonSize::Small}
                        on_click={cx.listener(move |this, _, _, cx| this.open(ix, cx))}
                    >
                        {format!("← {}", self.pages[ix].title)}
                    </Button>
                }
                if let Some(ix) = next {
                    <Button
                        variant={ButtonVariant::Secondary}
                        size={ButtonSize::Small}
                        ml_auto
                        on_click={cx.listener(move |this, _, _, cx| this.open(ix, cx))}
                    >
                        {format!("{} →", self.pages[ix].title)}
                    </Button>
                }
            </div>
        }
    }
}

/// A full-width wrapper holding one block.
fn column() -> Div {
    div().flex_none().w(px(CONTENT_WIDTH)).max_w_full()
}

/// The space above a block, following the typography of the shadcn docs.
fn top_spacing(block: &Block, previous: Option<&Block>) -> Pixels {
    match (block, previous) {
        (_, None) => px(40.),
        (Block::Heading(_), _) => px(48.),
        (_, Some(Block::Heading(_))) => px(12.),
        (Block::Code(_) | Block::Callout { .. }, _) => px(24.),
        _ => px(16.),
    }
}

fn heading(title: SharedString) -> Div {
    markup! {
        <div text_xl font_weight={FontWeight::SEMIBOLD}>{title}</div>
    }
}

/// A paragraph where code spans are shown as inline code.
fn paragraph(spans: &[Span], window: &Window, cx: &App) -> Div {
    markup! {
        <div text_size={px(15.)} line_height={relative(1.625)}>
            {styled_spans(spans, cx.theme().foreground, window, cx)}
        </div>
    }
}

/// A bulleted list, with muted bullets in the indent like the shadcn docs.
fn list(items: &[Vec<Span>], window: &Window, cx: &App) -> Div {
    let bullet = cx.theme().muted_foreground;
    markup! {
        <div flex flex_col gap_2 pl={px(22.5)} text_size={px(15.)} line_height={relative(1.625)}>
            for item in items {
                <div relative pl={px(6.)}>
                    <div absolute left={px(-10.)} text_color={bullet}>"•"</div>
                    {styled_spans(item, cx.theme().foreground, window, cx)}
                </div>
            }
        </div>
    }
}

/// A note on a muted surface, like `<Callout>` in the shadcn docs.
fn callout(title: Option<SharedString>, text: &[Span], window: &Window, cx: &App) -> Div {
    let theme = cx.theme();
    markup! {
        <div
            flex
            flex_col
            gap_0p5
            px_4
            py_3
            rounded_2xl
            bg={code_background(theme)}
            text_sm
            line_height={relative(1.625)}
        >
            if let Some(title) = title {
                <div font_weight={FontWeight::MEDIUM} text_color={theme.card_foreground}>{title}</div>
            }
            {styled_spans(text, theme.card_foreground.opacity(0.8), window, cx)}
        </div>
    }
}

/// Text in `color` where code spans are shown as inline code.
fn styled_spans(spans: &[Span], color: Hsla, window: &Window, cx: &App) -> StyledText {
    let theme = cx.theme();
    let font = window.text_style().font();
    let font = Font {
        family: theme.font_sans.clone(),
        ..font
    };
    let code_font = Font {
        family: theme.font_mono.clone(),
        ..font.clone()
    };
    let content: String = spans.iter().map(|span| span.text.as_str()).collect();
    let runs = spans
        .iter()
        .map(|span| TextRun {
            len: span.text.len(),
            font: if span.code {
                code_font.clone()
            } else {
                font.clone()
            },
            color,
            background_color: span.code.then_some(theme.muted),
            underline: None,
            strikethrough: None,
        })
        .collect();
    StyledText::new(content).with_runs(runs)
}

/// A table whose column widths follow the length of their longest cell.
fn render_table(table: &Table, cx: &App) -> Div {
    let theme = cx.theme();
    let widths = column_widths(table);
    markup! {
        <div flex flex_col w_full text_sm>
            <div flex border_b_1 border_color={theme.border} font_weight={FontWeight::MEDIUM}>
                {..table_cells(0, &table.header, &widths, cx)}
            </div>
            for (ix, row) in table.rows.iter().enumerate() {
                <div flex border_b_1 border_color={theme.border}>
                    {..table_cells(ix + 1, row, &widths, cx)}
                </div>
            }
        </div>
    }
}

/// The cells of row `row` (0 is the header). Their content wraps inside the column width.
fn table_cells(row: usize, cells: &[Vec<Span>], widths: &[f32], cx: &App) -> Vec<Div> {
    cells
        .iter()
        .zip(widths)
        .enumerate()
        .map(|(column, (cell, width))| {
            div()
                .debug_selector(|| format!("table-cell-{row}-{column}"))
                .flex()
                .flex_wrap()
                .items_center()
                .gap_1()
                .w(relative(*width))
                .min_w_0()
                .p_2()
                .children(cell.iter().enumerate().map(|(ix, span)| {
                    table_span(span, cx)
                        .debug_selector(|| format!("table-span-{row}-{column}-{ix}"))
                }))
        })
        .collect()
}

fn table_span(span: &Span, cx: &App) -> Div {
    let text = SharedString::from(span.text.clone());
    if span.code {
        inline_code(text, cx).min_w_0()
    } else {
        div().min_w_0().child(text)
    }
}

/// The width of one character of table text, and the padding a cell adds around it.
const TABLE_CHAR_WIDTH: f32 = 7.7;
const TABLE_CELL_PADDING: f32 = 24.;

/// Each column's share of the width, like the automatic layout of an HTML table: every
/// column gets at least its longest word, and the rest of the width follows the longest cells.
fn column_widths(table: &Table) -> Vec<f32> {
    let columns = 0..table.header.len();
    let narrowest: Vec<f32> = columns
        .clone()
        .map(|ix| column_width(table, ix, longest_word))
        .collect();
    let widest: Vec<f32> = columns
        .map(|ix| column_width(table, ix, cell_length))
        .collect();
    let (min_total, max_total) = (narrowest.iter().sum::<f32>(), widest.iter().sum::<f32>());
    let widths: Vec<f32> = if max_total <= CONTENT_WIDTH {
        widest
    } else if min_total >= CONTENT_WIDTH {
        narrowest
    } else {
        let share = (CONTENT_WIDTH - min_total) / (max_total - min_total);
        narrowest
            .iter()
            .zip(&widest)
            .map(|(min, max)| min + (max - min) * share)
            .collect()
    };
    let total: f32 = widths.iter().sum();
    widths.iter().map(|width| width / total).collect()
}

/// The pixel width of column `ix` when each cell takes `length` characters.
fn column_width(table: &Table, ix: usize, length: fn(&[Span]) -> usize) -> f32 {
    let characters = std::iter::once(&table.header)
        .chain(&table.rows)
        .filter_map(|row| row.get(ix))
        .map(|cell| length(cell))
        .max()
        .unwrap_or(0)
        .max(1);
    characters as f32 * TABLE_CHAR_WIDTH + TABLE_CELL_PADDING
}

fn cell_length(cell: &[Span]) -> usize {
    cell.iter().map(|span| span.text.chars().count()).sum()
}

fn longest_word(cell: &[Span]) -> usize {
    cell.iter()
        .flat_map(|span| span.text.split_whitespace())
        .map(|word| word.chars().count())
        .max()
        .unwrap_or(0)
}

fn inline_code(text: impl Into<SharedString>, cx: &App) -> Div {
    let theme = cx.theme();
    let text: SharedString = text.into();
    markup! {
        <div
            px_1
            rounded={theme.radius_sm}
            bg={theme.muted}
            font_family={theme.font_mono.clone()}
            text_size={px(12.8)}
        >
            {text}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cell(text: &str) -> Vec<Span> {
        vec![Span {
            text: text.into(),
            code: false,
        }]
    }

    #[test]
    fn column_widths_follow_the_longest_cells() {
        let table = Table {
            header: vec![cell("ab"), cell("c")],
            rows: vec![vec![cell("a"), cell("abcdef")]],
        };
        let (ab, abcdef) = (
            2. * TABLE_CHAR_WIDTH + TABLE_CELL_PADDING,
            6. * TABLE_CHAR_WIDTH + TABLE_CELL_PADDING,
        );
        assert_eq!(
            column_widths(&table),
            [ab / (ab + abcdef), abcdef / (ab + abcdef)]
        );
    }

    #[test]
    fn long_column_keeps_room_for_the_longest_word_of_the_others() {
        let long_type = "ButtonSize::ExtraSmall | Small | Medium | Large | IconExtraSmall | IconSmall | Icon | IconLarge";
        let table = Table {
            header: vec![cell("Attribute"), cell("Type"), cell("Default")],
            rows: vec![vec![cell("icon_start"), cell(long_type), cell("Medium")]],
        };
        let widths = column_widths(&table);
        let attribute = widths[0] * CONTENT_WIDTH;
        assert!(
            attribute >= 10. * TABLE_CHAR_WIDTH + TABLE_CELL_PADDING,
            "{widths:?}"
        );
        assert!((widths.iter().sum::<f32>() - 1.).abs() < 1e-5);
    }

    struct TableView(Table);

    impl Render for TableView {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().w(px(CONTENT_WIDTH)).child(render_table(&self.0, cx))
        }
    }

    #[gpui::test]
    fn table_content_stays_inside_its_cells(cx: &mut gpui::TestAppContext) {
        cx.update(rustcn::init);
        let tables = crate::pages::all()
            .into_iter()
            .flat_map(|page| page.blocks)
            .filter_map(|block| match block {
                Block::Table(table) => Some(table),
                _ => None,
            });
        for table in tables {
            let rows: Vec<Vec<Vec<Span>>> = std::iter::once(&table.header)
                .chain(&table.rows)
                .cloned()
                .collect();
            let (_, cx) = cx.add_window_view(|_, _| TableView(table));
            let mut words = Vec::new();
            for (row, cells) in rows.iter().enumerate() {
                for (column, spans) in cells.iter().enumerate() {
                    let cell = bounds(cx, format!("table-cell-{row}-{column}"));
                    assert!(
                        cell.right() <= px(CONTENT_WIDTH + 0.5),
                        "cell {row}-{column}"
                    );
                    for (ix, text) in spans.iter().enumerate() {
                        let span = bounds(cx, format!("table-span-{row}-{column}-{ix}"));
                        assert!(
                            span.right() <= cell.right() + px(0.5),
                            "span {row}-{column}-{ix}: {span:?} outside {cell:?}"
                        );
                        words.push((text.clone(), span.size.height));
                    }
                }
            }
            for code in [false, true] {
                let kind = words.iter().filter(|(span, _)| span.code == code);
                let one_line = kind.clone().map(|(_, height)| *height).min();
                for (span, height) in kind.filter(|(span, _)| !span.text.contains(' ')) {
                    let one_line = one_line.unwrap_or(*height);
                    assert!(
                        *height < one_line * 1.5,
                        "{:?} is cut into lines",
                        span.text
                    );
                }
            }
        }
    }

    fn bounds(cx: &mut gpui::VisualTestContext, selector: String) -> gpui::Bounds<Pixels> {
        let selector: &'static str = Box::leak(selector.into_boxed_str());
        cx.debug_bounds(selector).expect("element was rendered")
    }
}
