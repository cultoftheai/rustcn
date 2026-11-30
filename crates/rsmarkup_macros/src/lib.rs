//! Procedural macro behind `markup!`: JSX-like markup expanded into GPUI builder chains.
//!
//! Users depend on the `rsmarkup` crate, which re-exports the macro.

mod ast;
mod codegen;

use proc_macro::TokenStream;
use quote::ToTokens;

/// Expands JSX-like markup into builder method chains.
///
/// See `docs/markup-syntax.md` for the full syntax contract.
#[proc_macro]
pub fn markup(input: TokenStream) -> TokenStream {
    syn::parse_macro_input!(input as ast::Root)
        .into_token_stream()
        .into()
}
