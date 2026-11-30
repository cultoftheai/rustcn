//! Expansion of the `markup!` syntax tree into builder method chains.
//!
//! Children without control flow become a plain chain (`Tag::new().a(x).child(y)`).
//! Children with control flow become a block that rebinds a hygienic local
//! (`{ let __markup = Tag::new(); let __markup = if c { .. } else { __markup }; __markup }`).

use proc_macro2::{Ident, Span, TokenStream};
use quote::{ToTokens, quote, quote_spanned};
use syn::Path;

use crate::ast::{
    Attr, AttrValue, Element, Else, ForNode, Fragment, IfNode, MatchNode, Node, Root,
};

impl ToTokens for Root {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        match self.nodes.as_slice() {
            [Node::Element(element)] => element.to_tokens(tokens),
            nodes => tokens.extend(fragment(nodes)),
        }
    }
}

impl ToTokens for Element {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let constructor = constructor(&self.name);
        tokens.extend(builder(constructor, &self.attrs, &self.children));
    }
}

impl ToTokens for Fragment {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        tokens.extend(fragment(&self.children));
    }
}

impl ToTokens for Attr {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let name = &self.name;
        let args = match &self.value {
            AttrValue::Flag => TokenStream::new(),
            AttrValue::Shorthand => name.to_token_stream(),
            AttrValue::Args(args) => args.to_token_stream(),
            AttrValue::Lit(lit) => lit.to_token_stream(),
            AttrValue::Element(element) => element.to_token_stream(),
            AttrValue::Fragment(fragment) => fragment.to_token_stream(),
        };
        tokens.extend(quote!(.#name(#args)));
    }
}

/// `Tag::new()` for components (uppercase last segment), `tag()` otherwise,
/// spanned to the tag name so `#[track_caller]` sees the markup location.
fn constructor(path: &Path) -> TokenStream {
    let tag = &path
        .segments
        .last()
        .expect("a tag path has a segment")
        .ident;
    let span = tag.span();
    if tag.to_string().starts_with(char::is_uppercase) {
        quote_spanned!(span=> #path::new())
    } else {
        quote_spanned!(span=> #path())
    }
}

fn fragment(nodes: &[Node]) -> TokenStream {
    builder(quote!(::rsmarkup::Fragment::new()), &[], nodes)
}

fn builder(constructor: TokenStream, attrs: &[Attr], children: &[Node]) -> TokenStream {
    let head = quote!(#constructor #(#attrs)*);
    if has_control_flow(children) {
        let var = markup_var();
        let statements = statements(children);
        quote!({ let #var = #head; #statements #var })
    } else {
        let calls = chain(children);
        quote!(#head #calls)
    }
}

fn has_control_flow(nodes: &[Node]) -> bool {
    nodes.iter().any(|node| match node {
        Node::If(_) | Node::For(_) | Node::Match(_) => true,
        Node::Fragment(fragment) => has_control_flow(&fragment.children),
        _ => false,
    })
}

fn chain(nodes: &[Node]) -> TokenStream {
    nodes.iter().map(child_call).collect()
}

fn child_call(node: &Node) -> TokenStream {
    match node {
        Node::Element(element) => quote!(.child(#element)),
        Node::Fragment(fragment) => chain(&fragment.children),
        Node::Text(lit) => quote!(.child(#lit)),
        Node::Expr(expr) => quote!(.child(#expr)),
        Node::Spread(iter) => quote!(.children(#iter)),
        Node::If(_) | Node::For(_) | Node::Match(_) => {
            unreachable!("control flow is expanded as statements")
        }
    }
}

fn markup_var() -> Ident {
    Ident::new("__markup", Span::mixed_site())
}

fn statements(nodes: &[Node]) -> TokenStream {
    nodes.iter().map(statement).collect()
}

fn statement(node: &Node) -> TokenStream {
    let var = markup_var();
    match node {
        Node::Fragment(fragment) => statements(&fragment.children),
        Node::If(node) => {
            let expr = if_chain(node);
            quote!(let #var = #expr;)
        }
        Node::For(node) => for_loop(node),
        Node::Match(node) => match_arms(node),
        node => {
            let call = child_call(node);
            quote!(let #var = #var #call;)
        }
    }
}

fn branch(nodes: &[Node]) -> TokenStream {
    let var = markup_var();
    let statements = statements(nodes);
    quote!({ #statements #var })
}

fn if_chain(node: &IfNode) -> TokenStream {
    let cond = &node.cond;
    let then = branch(&node.then);
    let otherwise = match &node.otherwise {
        Some(Else::If(node)) => if_chain(node),
        Some(Else::Nodes(nodes)) => branch(nodes),
        None => branch(&[]),
    };
    quote!(if #cond #then else #otherwise)
}

fn for_loop(node: &ForNode) -> TokenStream {
    let var = markup_var();
    let ForNode { pat, iter, body } = node;
    let body = branch(body);
    quote!(let #var = { let mut #var = #var; for #pat in #iter { #var = #body; } #var };)
}

fn match_arms(node: &MatchNode) -> TokenStream {
    let var = markup_var();
    let expr = &node.expr;
    let arms = node.arms.iter().map(|arm| {
        let pat = &arm.pat;
        let guard = arm.guard.as_ref().map(|guard| quote!(if #guard));
        let body = branch(&arm.body);
        quote!(#pat #guard => #body,)
    });
    quote!(let #var = match #expr { #(#arms)* };)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn normalize(tokens: TokenStream) -> String {
        tokens.to_string().split_whitespace().collect()
    }

    fn expand(input: TokenStream) -> String {
        let root: Root = syn::parse2(input).expect("input parses");
        normalize(root.to_token_stream())
    }

    fn parse_error(input: TokenStream) -> String {
        syn::parse2::<Root>(input)
            .err()
            .expect("input fails")
            .to_string()
    }

    #[test]
    fn spec_example() {
        let input = quote! {
            <Button
                variant={ButtonVariant::Primary}
                size={ButtonSize::Large}
                disabled={self.is_saving}
                on_click={cx.listener(Self::handle_save)}
            >
                "Zapisz zmiany"
            </Button>
        };
        let expected = "Button::new().variant(ButtonVariant::Primary).size(ButtonSize::Large)\
            .disabled(self.is_saving).on_click(cx.listener(Self::handle_save)).child(\"Zapisz zmiany\")";
        assert_eq!(expand(input), normalize(expected.parse().unwrap()));
    }

    #[test]
    fn element_constructors() {
        assert_eq!(expand(quote!(<div/>)), normalize(quote!(div())));
        assert_eq!(
            expand(quote!(<ui::Card/>)),
            normalize(quote!(ui::Card::new()))
        );
        assert_eq!(
            expand(quote!(<gpui::div></gpui::div>)),
            normalize(quote!(gpui::div()))
        );
    }

    #[test]
    fn attribute_forms() {
        let input = quote! {
            <Input flex label="Save" max=10 {disabled} on_mouse_down={MouseButton::Left, handler} on:click={h} />
        };
        let expected = quote! {
            Input::new().flex().label("Save").max(10).disabled(disabled)
                .on_mouse_down(MouseButton::Left, handler).on_click(h)
        };
        assert_eq!(expand(input), normalize(expected));
    }

    #[test]
    fn slot_values() {
        let input = quote! {
            <Dialog footer=<Button>"Ok"</Button> header=<>"a" "b"</> />
        };
        let expected = quote! {
            Dialog::new()
                .footer(Button::new().child("Ok"))
                .header(::rsmarkup::Fragment::new().child("a").child("b"))
        };
        assert_eq!(expand(input), normalize(expected));
    }

    #[test]
    fn static_children_and_flattened_fragments() {
        let input = quote! {
            <div>"text" {value} {..items} <span/> <>"a" {b}</></div>
        };
        let expected = quote! {
            div().child("text").child(value).children(items).child(span()).child("a").child(b)
        };
        assert_eq!(expand(input), normalize(expected));
    }

    #[test]
    fn multiple_roots_become_a_fragment() {
        let expected = quote!(::rsmarkup::Fragment::new().child(div()).child("x"));
        assert_eq!(expand(quote!(<div/> "x")), normalize(expected.clone()));
        assert_eq!(expand(quote!(<><div/> "x"</>)), normalize(expected));
    }

    #[test]
    fn if_else_chain_rebinds() {
        let input = quote! {
            <div>"a" if c { "b" } else if let Some(x) = o { {x} } else { <span/> }</div>
        };
        let expected = quote! {{
            let __markup = div();
            let __markup = __markup.child("a");
            let __markup = if c { let __markup = __markup.child("b"); __markup }
                else if let Some(x) = o { let __markup = __markup.child(x); __markup }
                else { let __markup = __markup.child(span()); __markup };
            __markup
        }};
        assert_eq!(expand(input), normalize(expected));
    }

    #[test]
    fn if_without_else_keeps_builder() {
        let expected = quote! {{
            let __markup = div();
            let __markup = if c { let __markup = __markup.child("b"); __markup } else { __markup };
            __markup
        }};
        assert_eq!(expand(quote!(<div>if c { "b" }</div>)), normalize(expected));
    }

    #[test]
    fn for_loop_rebinds() {
        let expected = quote! {{
            let __markup = div();
            let __markup = {
                let mut __markup = __markup;
                for (i, item) in items.iter().enumerate() {
                    __markup = { let __markup = __markup.child(item); __markup };
                }
                __markup
            };
            __markup
        }};
        let input = quote!(<div>for (i, item) in items.iter().enumerate() { {item} }</div>);
        assert_eq!(expand(input), normalize(expected));
    }

    #[test]
    fn match_arms_rebind() {
        let input = quote! {
            <div>match state {
                State::A(n) if n > 0 => { "pos" {n} }
                State::B => <span/>,
                _ => "other",
            }</div>
        };
        let expected = quote! {{
            let __markup = div();
            let __markup = match state {
                State::A(n) if n > 0 => { let __markup = __markup.child("pos"); let __markup = __markup.child(n); __markup },
                State::B => { let __markup = __markup.child(span()); __markup },
                _ => { let __markup = __markup.child("other"); __markup },
            };
            __markup
        }};
        assert_eq!(expand(input), normalize(expected));
    }

    #[test]
    fn mismatched_closing_tag() {
        let error = parse_error(quote!(<Card>"x"</Button>));
        assert_eq!(error, "mismatched closing tag, expected `</Card>`");
    }

    #[test]
    fn missing_closing_tag() {
        let error = parse_error(quote!(<ui::Card>"x"));
        assert_eq!(error, "missing closing tag `</ui::Card>`");
    }

    #[test]
    fn unexpected_node() {
        let error = parse_error(quote!(<div>foo</div>));
        assert!(error.starts_with("expected an element"), "{error}");
    }
}
