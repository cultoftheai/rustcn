//! The middle column: the page title, its blocks and the previous / next links.

use gpui::{
    AnyElement, App, Context, Div, Font, FontWeight, IntoElement, Pixels, SharedString, Stateful,
    StyledText, TextRun, Window, div, prelude::*, px, relative,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use super::code::MONO_FONT;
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
                        if let Some(ix) = previous {
                            <Button
                                variant={ButtonVariant::Secondary}
                                size={ButtonSize::Icon}
                                w={px(28.)}
                                h={px(28.)}
                                on_click={cx.listener(move |this, _, _, cx| this.open(ix, cx))}
                            >
                                "←"
                            </Button>
                        }
                        if let Some(ix) = next {
                            <Button
                                variant={ButtonVariant::Secondary}
                                size={ButtonSize::Icon}
                                w={px(28.)}
                                h={px(28.)}
                                on_click={cx.listener(move |this, _, _, cx| this.open(ix, cx))}
                            >
                                "→"
                            </Button>
                        }
                    </div>
                </div>
                <div text_base max_w={relative(0.8)} text_color={cx.theme().muted_foreground}>
                    {page.description.clone()}
                </div>
            </div>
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
            Block::Code(code) => self
                .render_code_block(ix, code.clone(), cx)
                .into_any_element(),
            Block::Preview(example) => self
                .render_preview(ix, example, window, cx)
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
    div().flex_none().w_full().max_w(px(CONTENT_WIDTH))
}

/// The space above a block, following the typography of the shadcn docs.
fn top_spacing(block: &Block, previous: Option<&Block>) -> Pixels {
    match (block, previous) {
        (_, None) => px(40.),
        (Block::Heading(_), _) => px(48.),
        (_, Some(Block::Heading(_))) => px(12.),
        (Block::Code(_), _) => px(24.),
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
    let theme = cx.theme();
    let font = window.text_style().font();
    let code_font = Font {
        family: MONO_FONT.into(),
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
            color: theme.foreground,
            background_color: span.code.then_some(theme.muted),
            underline: None,
            strikethrough: None,
        })
        .collect();
    markup! {
        <div text_size={px(15.)} line_height={relative(1.625)}>
            {StyledText::new(content).with_runs(runs)}
        </div>
    }
}

/// A table whose column widths follow the length of their longest cell.
fn render_table(table: &Table, cx: &App) -> Div {
    let theme = cx.theme();
    let widths = column_widths(table);
    markup! {
        <div flex flex_col w_full text_sm>
            <div flex border_b_1 border_color={theme.border} font_weight={FontWeight::MEDIUM}>
                {..table_cells(&table.header, &widths, cx)}
            </div>
            for row in &table.rows {
                <div flex border_b_1 border_color={theme.border}>
                    {..table_cells(row, &widths, cx)}
                </div>
            }
        </div>
    }
}

fn table_cells(row: &[Vec<Span>], widths: &[f32], cx: &App) -> Vec<Div> {
    row.iter()
        .zip(widths)
        .map(|(cell, width)| {
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_1()
                .w(relative(*width))
                .p_2()
                .children(cell.iter().map(|span| table_span(span, cx)))
        })
        .collect()
}

fn table_span(span: &Span, cx: &App) -> AnyElement {
    if span.code {
        inline_code(span.text.clone(), cx).into_any_element()
    } else {
        SharedString::from(span.text.clone()).into_any_element()
    }
}

/// Each column's share of the width, proportional to the length of its longest cell.
fn column_widths(table: &Table) -> Vec<f32> {
    let cell_len = |cell: &Vec<Span>| {
        cell.iter()
            .map(|span| span.text.chars().count())
            .sum::<usize>()
    };
    let lengths: Vec<usize> = (0..table.header.len())
        .map(|column| {
            std::iter::once(&table.header)
                .chain(&table.rows)
                .filter_map(|row| row.get(column))
                .map(cell_len)
                .max()
                .unwrap_or(0)
                .max(1)
        })
        .collect();
    let total: usize = lengths.iter().sum();
    lengths
        .iter()
        .map(|length| *length as f32 / total as f32)
        .collect()
}

fn inline_code(text: impl Into<SharedString>, cx: &App) -> Div {
    let theme = cx.theme();
    let text: SharedString = text.into();
    markup! {
        <div
            px_1
            rounded={theme.radius_sm}
            bg={theme.muted}
            font_family={MONO_FONT}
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
        assert_eq!(column_widths(&table), [0.25, 0.75]);
    }
}
