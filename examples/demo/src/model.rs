//! The documentation model: pages built from blocks, parsed from the markdown files in `docs/`.

use gpui::{AnyElement, AnyView, App, SharedString, Window};

/// The sidebar group a page is listed in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Sections,
    Components,
}

/// One documentation page.
#[derive(Debug)]
pub struct Page {
    pub title: SharedString,
    pub description: SharedString,
    pub group: Group,
    pub blocks: Vec<Block>,
}

impl Page {
    /// The `## heading` blocks with their block index, as listed in "On This Page".
    pub fn headings(&self) -> impl Iterator<Item = (usize, SharedString)> + '_ {
        self.blocks
            .iter()
            .enumerate()
            .filter_map(|(ix, block)| match block {
                Block::Heading(title) => Some((ix, title.clone())),
                _ => None,
            })
    }

    /// The live examples shown on the page.
    pub fn examples(&self) -> impl Iterator<Item = &Example> + '_ {
        self.blocks.iter().filter_map(|block| match block {
            Block::Preview(example) => Some(example),
            _ => None,
        })
    }
}

/// A piece of page content.
#[derive(Debug, PartialEq)]
pub enum Block {
    /// A section heading, listed in "On This Page".
    Heading(SharedString),
    /// A paragraph.
    Text(Vec<Span>),
    /// A standalone code block with a copy button.
    Code(SharedString),
    /// A live example with its source code below it.
    Preview(Example),
    /// A table, such as an API reference.
    Table(Table),
    /// Links to every component page.
    ComponentsList,
}

/// A run of text, shown as inline code when `code` is set.
#[derive(Clone, Debug, PartialEq)]
pub struct Span {
    pub text: String,
    pub code: bool,
}

/// A table with a header row; every cell is a list of spans.
#[derive(Debug, PartialEq)]
pub struct Table {
    pub header: Vec<Vec<Span>>,
    pub rows: Vec<Vec<Vec<Span>>>,
}

/// A live example and the source file that renders it.
#[derive(Clone, Copy, Debug)]
pub struct Example {
    pub name: &'static str,
    pub source: &'static str,
    pub preview: Preview,
}

/// Examples are identified by their unique name.
impl PartialEq for Example {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

/// How an example is rendered.
#[derive(Clone, Copy, Debug)]
pub enum Preview {
    /// A stateless element, rebuilt on every frame.
    Element(fn(&mut Window, &mut App) -> AnyElement),
    /// A stateful view, created once and kept while the app runs.
    #[expect(
        dead_code,
        reason = "used by `view_example!`; remove this attribute when the first stateful example is added"
    )]
    View(fn(&mut Window, &mut App) -> AnyView),
}
