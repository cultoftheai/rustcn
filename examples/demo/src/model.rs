//! The documentation model: pages built from blocks, parsed from the markdown files in `docs/`.

use gpui::{AnyElement, AnyView, App, SharedString, Window};

/// The sidebar group a page is listed in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Sections,
    Components,
    AiElements,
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
            Block::Preview(example, _) => Some(example),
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
    /// A bulleted list; every item is a list of spans.
    List(Vec<Vec<Span>>),
    /// A highlighted note with an optional title, like `<Callout>` in the shadcn docs.
    Callout {
        title: Option<SharedString>,
        text: Vec<Span>,
    },
    /// A standalone code block with a copy button.
    Code(SharedString),
    /// A live example with its source code below it.
    Preview(Example, PreviewLayout),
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

/// The default minimum height of a preview area (shadcn `h-72`), also the height of its
/// expanded source.
pub const PREVIEW_HEIGHT: f32 = 288.;

/// The default padding around the example (shadcn `p-10`).
pub const PREVIEW_PADDING: f32 = 40.;

/// How the area of a live example is laid out, like `previewClassName` and `align` on
/// `<ComponentPreview>` in the shadcn docs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PreviewLayout {
    pub height: PreviewHeight,
    /// The padding around the example in pixels: top, right, bottom and left.
    pub padding: [f32; 4],
    pub align: PreviewAlign,
    /// Whether the example renders with a blue primary color (`theme-blue`).
    pub blue: bool,
}

impl Default for PreviewLayout {
    fn default() -> Self {
        Self {
            height: PreviewHeight::AtLeast(PREVIEW_HEIGHT),
            padding: [PREVIEW_PADDING; 4],
            align: PreviewAlign::Center,
            blue: false,
        }
    }
}

/// The height of a preview area in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PreviewHeight {
    /// Fits the example (`h-auto`).
    Fit,
    /// Exactly this high, so the example can fill it (`h-96`).
    Exact(f32),
    /// At least this high (`min-h-[560px]`).
    AtLeast(f32),
}

/// Where the example sits vertically in its preview area.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PreviewAlign {
    Start,
    #[default]
    Center,
    End,
}

/// How an example is rendered.
#[derive(Clone, Copy, Debug)]
pub enum Preview {
    /// A stateless element, rebuilt on every frame.
    Element(fn(&mut Window, &mut App) -> AnyElement),
    /// A stateful view, created once and kept while the app runs.
    View(fn(&mut Window, &mut App) -> AnyView),
}
