//! JSX-like markup for GPUI.
//!
//! `markup!` turns markup into ordinary GPUI builder chains: elements become
//! constructor calls, attributes become method calls and children become
//! `.child(..)` / `.children(..)` calls. The syntax is described in
//! `docs/markup-syntax.md`.
//!
//! ```ignore
//! use gpui::{Context, IntoElement, Render, Window, div, prelude::*};
//! use rsmarkup::prelude::*;
//!
//! struct Counter {
//!     count: usize,
//! }
//!
//! impl Render for Counter {
//!     fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
//!         markup! {
//!             <div flex flex_col gap_2>
//!                 "Count: " {self.count.to_string()}
//!                 if self.count > 10 {
//!                     <div text_color={gpui::red()}>"That is a lot"</div>
//!                 }
//!             </div>
//!         }
//!     }
//! }
//! ```

extern crate self as rsmarkup;

use gpui::{AnyElement, Div, IntoElement, div, prelude::*};

pub use rsmarkup_macros::markup;

/// Several type-erased elements, produced by a fragment (`<>..</>`) or a
/// multi-root `markup!` invocation.
///
/// Pass it to a builder with `.children(fragment)` or `{..fragment}`.
#[derive(Default)]
pub struct Fragment(Vec<AnyElement>);

impl Fragment {
    /// Creates an empty fragment.
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends one element.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.0.push(child.into_any_element());
        self
    }

    /// Appends every element of `children`.
    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.0
            .extend(children.into_iter().map(IntoElement::into_any_element));
        self
    }
}

impl IntoIterator for Fragment {
    type Item = AnyElement;
    type IntoIter = std::vec::IntoIter<AnyElement>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

/// Used as a single element, e.g. a slot value such as `footer=<>..</>`, a fragment
/// lays its children out in a row with a small gap.
impl IntoElement for Fragment {
    type Element = Div;

    fn into_element(self) -> Self::Element {
        div().flex().items_center().gap_2().children(self.0)
    }
}

/// Everything needed to write markup: `use rsmarkup::prelude::*;`.
pub mod prelude {
    pub use crate::Fragment;
    pub use rsmarkup_macros::markup;
}
