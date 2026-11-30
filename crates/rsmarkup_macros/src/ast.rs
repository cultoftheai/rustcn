//! Syntax tree of `markup!` markup and its parsers.

use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{Expr, Ident, Lit, Pat, Path, Result, Token, braced, token};

/// The whole macro input: zero or more root nodes.
pub struct Root {
    pub nodes: Vec<Node>,
}

/// A single piece of markup.
pub enum Node {
    Element(Element),
    Fragment(Fragment),
    Text(Lit),
    Expr(Expr),
    Spread(Expr),
    If(IfNode),
    For(ForNode),
    Match(MatchNode),
}

/// `<Name attrs...>children</Name>` or `<Name attrs... />`.
pub struct Element {
    pub name: Path,
    pub attrs: Vec<Attr>,
    pub children: Vec<Node>,
}

/// `<>children</>`.
pub struct Fragment {
    pub children: Vec<Node>,
}

/// A prop: `name`, `name=value`, `a:b=value` or `{name}`.
pub struct Attr {
    pub name: Ident,
    pub value: AttrValue,
}

/// What a prop passes to its method.
pub enum AttrValue {
    Flag,
    Shorthand,
    Args(Punctuated<Expr, Token![,]>),
    Lit(Lit),
    Element(Element),
    Fragment(Fragment),
}

/// `if cond { nodes } else ...`, including `if let`.
pub struct IfNode {
    pub cond: Expr,
    pub then: Vec<Node>,
    pub otherwise: Option<Else>,
}

/// The `else` part of an [`IfNode`].
pub enum Else {
    If(Box<IfNode>),
    Nodes(Vec<Node>),
}

/// `for pat in iter { nodes }`.
pub struct ForNode {
    pub pat: Pat,
    pub iter: Expr,
    pub body: Vec<Node>,
}

/// `match expr { arms }`.
pub struct MatchNode {
    pub expr: Expr,
    pub arms: Vec<MatchArm>,
}

/// `Pat if guard => { nodes }` or `Pat => node`.
pub struct MatchArm {
    pub pat: Pat,
    pub guard: Option<Expr>,
    pub body: Vec<Node>,
}

impl Parse for Root {
    fn parse(input: ParseStream) -> Result<Self> {
        Ok(Self {
            nodes: parse_nodes(input)?,
        })
    }
}

impl Parse for Node {
    fn parse(input: ParseStream) -> Result<Self> {
        if peek_fragment(input) {
            input.parse().map(Node::Fragment)
        } else if input.peek(Token![<]) {
            input.parse().map(Node::Element)
        } else if input.peek(token::Brace) {
            parse_braced_child(input)
        } else if input.peek(Token![if]) {
            input.parse().map(Node::If)
        } else if input.peek(Token![for]) {
            input.parse().map(Node::For)
        } else if input.peek(Token![match]) {
            input.parse().map(Node::Match)
        } else if input.peek(Lit) {
            input.parse().map(Node::Text)
        } else {
            Err(input.error(
                "expected an element, a fragment, a literal, `{expr}`, `if`, `for` or `match`",
            ))
        }
    }
}

impl Parse for Element {
    fn parse(input: ParseStream) -> Result<Self> {
        input.parse::<Token![<]>()?;
        let name = Path::parse_mod_style(input)?;
        let attrs = parse_attrs(input)?;
        if input.peek(Token![/]) {
            input.parse::<Token![/]>()?;
            input.parse::<Token![>]>()?;
            return Ok(Self {
                name,
                attrs,
                children: Vec::new(),
            });
        }
        input.parse::<Token![>]>()?;
        let closing = format!("</{}>", tag_name(&name));
        let children = parse_children(input, &name, &closing)?;
        parse_closing_tag(input, &name)?;
        Ok(Self {
            name,
            attrs,
            children,
        })
    }
}

impl Parse for Fragment {
    fn parse(input: ParseStream) -> Result<Self> {
        let open = input.parse::<Token![<]>()?;
        input.parse::<Token![>]>()?;
        let children = parse_children(input, &open, "</>")?;
        input.parse::<Token![<]>()?;
        input.parse::<Token![/]>()?;
        input.parse::<Token![>]>()?;
        Ok(Self { children })
    }
}

impl Parse for Attr {
    fn parse(input: ParseStream) -> Result<Self> {
        if input.peek(token::Brace) {
            return parse_shorthand(input);
        }
        let name = parse_attr_name(input)?;
        let value = if input.peek(Token![=]) {
            input.parse::<Token![=]>()?;
            input.parse()?
        } else {
            AttrValue::Flag
        };
        Ok(Self { name, value })
    }
}

impl Parse for AttrValue {
    fn parse(input: ParseStream) -> Result<Self> {
        if input.peek(token::Brace) {
            let content;
            braced!(content in input);
            Ok(AttrValue::Args(Punctuated::parse_terminated(&content)?))
        } else if peek_fragment(input) {
            input.parse().map(AttrValue::Fragment)
        } else if input.peek(Token![<]) {
            input.parse().map(AttrValue::Element)
        } else {
            input.parse().map(AttrValue::Lit)
        }
    }
}

impl Parse for IfNode {
    fn parse(input: ParseStream) -> Result<Self> {
        input.parse::<Token![if]>()?;
        let cond = Expr::parse_without_eager_brace(input)?;
        let then = parse_block(input)?;
        let otherwise = if input.peek(Token![else]) {
            input.parse::<Token![else]>()?;
            Some(input.parse()?)
        } else {
            None
        };
        Ok(Self {
            cond,
            then,
            otherwise,
        })
    }
}

impl Parse for Else {
    fn parse(input: ParseStream) -> Result<Self> {
        if input.peek(Token![if]) {
            Ok(Else::If(Box::new(input.parse()?)))
        } else {
            parse_block(input).map(Else::Nodes)
        }
    }
}

impl Parse for ForNode {
    fn parse(input: ParseStream) -> Result<Self> {
        input.parse::<Token![for]>()?;
        let pat = Pat::parse_multi_with_leading_vert(input)?;
        input.parse::<Token![in]>()?;
        let iter = Expr::parse_without_eager_brace(input)?;
        let body = parse_block(input)?;
        Ok(Self { pat, iter, body })
    }
}

impl Parse for MatchNode {
    fn parse(input: ParseStream) -> Result<Self> {
        input.parse::<Token![match]>()?;
        let expr = Expr::parse_without_eager_brace(input)?;
        let content;
        braced!(content in input);
        let mut arms = Vec::new();
        while !content.is_empty() {
            arms.push(content.parse()?);
        }
        Ok(Self { expr, arms })
    }
}

impl Parse for MatchArm {
    fn parse(input: ParseStream) -> Result<Self> {
        let pat = Pat::parse_multi_with_leading_vert(input)?;
        let guard = if input.peek(Token![if]) {
            input.parse::<Token![if]>()?;
            Some(input.parse()?)
        } else {
            None
        };
        input.parse::<Token![=>]>()?;
        let body = if input.peek(token::Brace) {
            parse_block(input)?
        } else {
            vec![input.parse()?]
        };
        input.parse::<Option<Token![,]>>()?;
        Ok(Self { pat, guard, body })
    }
}

/// Joins the segments of a tag path with `::`, e.g. `ui::Card`.
pub fn tag_name(path: &Path) -> String {
    path.segments
        .iter()
        .map(|segment| segment.ident.to_string())
        .collect::<Vec<_>>()
        .join("::")
}

fn peek_fragment(input: ParseStream) -> bool {
    input.peek(Token![<]) && input.peek2(Token![>])
}

fn peek_closing_tag(input: ParseStream) -> bool {
    input.peek(Token![<]) && input.peek2(Token![/])
}

fn parse_nodes(input: ParseStream) -> Result<Vec<Node>> {
    let mut nodes = Vec::new();
    while !input.is_empty() {
        nodes.push(input.parse()?);
    }
    Ok(nodes)
}

fn parse_block(input: ParseStream) -> Result<Vec<Node>> {
    let content;
    braced!(content in input);
    parse_nodes(&content)
}

fn parse_children(
    input: ParseStream,
    open: &impl quote::ToTokens,
    closing: &str,
) -> Result<Vec<Node>> {
    let mut children = Vec::new();
    while !peek_closing_tag(input) {
        if input.is_empty() {
            let message = format!("missing closing tag `{closing}`");
            return Err(syn::Error::new_spanned(open, message));
        }
        children.push(input.parse()?);
    }
    Ok(children)
}

fn parse_closing_tag(input: ParseStream, open: &Path) -> Result<()> {
    input.parse::<Token![<]>()?;
    input.parse::<Token![/]>()?;
    let close = Path::parse_mod_style(input)?;
    if tag_name(&close) != tag_name(open) {
        let message = format!("mismatched closing tag, expected `</{}>`", tag_name(open));
        return Err(syn::Error::new_spanned(close, message));
    }
    input.parse::<Token![>]>()?;
    Ok(())
}

fn parse_braced_child(input: ParseStream) -> Result<Node> {
    let content;
    braced!(content in input);
    if content.peek(Token![..]) {
        content.parse::<Token![..]>()?;
        content.parse().map(Node::Spread)
    } else {
        content.parse().map(Node::Expr)
    }
}

fn parse_attrs(input: ParseStream) -> Result<Vec<Attr>> {
    let mut attrs = Vec::new();
    while !input.peek(Token![>]) && !input.peek(Token![/]) {
        attrs.push(input.parse()?);
    }
    Ok(attrs)
}

fn parse_shorthand(input: ParseStream) -> Result<Attr> {
    let content;
    braced!(content in input);
    Ok(Attr {
        name: content.parse()?,
        value: AttrValue::Shorthand,
    })
}

fn parse_attr_name(input: ParseStream) -> Result<Ident> {
    let name: Ident = input.parse()?;
    if !input.peek(Token![:]) {
        return Ok(name);
    }
    input.parse::<Token![:]>()?;
    let suffix: Ident = input.parse()?;
    Ok(Ident::new(&format!("{name}_{suffix}"), name.span()))
}
