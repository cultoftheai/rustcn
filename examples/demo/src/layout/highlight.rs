//! A small Rust + markup syntax highlighter for code blocks, colored like the shadcn docs
//! (`github-light-default` in light mode, `vesper` in dark mode).

use std::ops::Range;

use gpui::{HighlightStyle, Hsla, Rgba, rgb};
use rustcn::ThemeMode;

/// The kind of a highlighted piece of code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Token {
    Keyword,
    String,
    Constant,
    Comment,
    Type,
    Function,
    Tag,
    Attribute,
}

const KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "fn",
    "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref",
    "return", "self", "Self", "static", "struct", "super", "trait", "type", "use", "where",
    "while",
];

const CONSTANTS: &[&str] = &["true", "false", "None", "Some", "Ok", "Err"];

/// Colors of the token kinds for one theme mode.
pub struct Palette {
    pub text: Hsla,
    keyword: Rgba,
    string: Rgba,
    constant: Rgba,
    comment: Rgba,
    ty: Rgba,
    function: Rgba,
    tag: Rgba,
    attribute: Rgba,
}

impl Palette {
    /// The palette used by the shadcn docs for `mode`.
    pub fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self {
                text: rgb(0x1f2328).into(),
                keyword: rgb(0xcf222e),
                string: rgb(0x0a3069),
                constant: rgb(0x0550ae),
                comment: rgb(0x6e7781),
                ty: rgb(0x953800),
                function: rgb(0x8250df),
                tag: rgb(0x116329),
                attribute: rgb(0x0550ae),
            },
            ThemeMode::Dark => Self {
                text: rgb(0xffffff).into(),
                keyword: rgb(0xa0a0a0),
                string: rgb(0x99ffe4),
                constant: rgb(0xffc799),
                comment: rgb(0x8b8b8b),
                ty: rgb(0xffc799),
                function: rgb(0xffc799),
                tag: rgb(0xffc799),
                attribute: rgb(0xa0a0a0),
            },
        }
    }

    /// The highlight ranges of `code` in this palette.
    pub fn highlights(&self, code: &str) -> Vec<(Range<usize>, HighlightStyle)> {
        tokenize(code)
            .into_iter()
            .map(|(range, token)| (range, self.style(token)))
            .collect()
    }

    fn style(&self, token: Token) -> HighlightStyle {
        let color = match token {
            Token::Keyword => self.keyword,
            Token::String => self.string,
            Token::Constant => self.constant,
            Token::Comment => self.comment,
            Token::Type => self.ty,
            Token::Function => self.function,
            Token::Tag => self.tag,
            Token::Attribute => self.attribute,
        };
        HighlightStyle {
            color: Some(color.into()),
            ..Default::default()
        }
    }
}

/// Splits Rust code, including `markup!` tags and attributes, into highlighted byte ranges.
pub fn tokenize(code: &str) -> Vec<(Range<usize>, Token)> {
    let mut lexer = Lexer {
        code,
        pos: 0,
        in_tag: false,
        brace_depth: 0,
        tokens: Vec::new(),
    };
    lexer.run();
    lexer.tokens
}

struct Lexer<'a> {
    code: &'a str,
    pos: usize,
    in_tag: bool,
    brace_depth: usize,
    tokens: Vec<(Range<usize>, Token)>,
}

impl Lexer<'_> {
    fn run(&mut self) {
        while let Some(c) = self.peek(0) {
            self.step(c);
        }
    }

    fn step(&mut self, c: char) {
        match c {
            '/' if self.peek(1) == Some('/') => self.comment(),
            '"' => self.string(),
            'r' if self.at_raw_string() => self.raw_string(),
            '\'' => self.char_or_lifetime(),
            '<' if self.at_tag_open() => self.tag_open(),
            '>' if self.in_markup_tag() => self.tag_close(1),
            '/' if self.in_markup_tag() && self.peek(1) == Some('>') => self.tag_close(2),
            '{' | '}' if self.in_tag => self.brace(c),
            c if c.is_ascii_digit() => self.number(),
            c if is_ident_start(c) => self.ident(),
            c => self.pos += c.len_utf8(),
        }
    }

    fn comment(&mut self) {
        let end = self.code[self.pos..]
            .find('\n')
            .map_or(self.code.len(), |offset| self.pos + offset);
        self.push(end, Token::Comment);
    }

    fn string(&mut self) {
        let mut chars = self.code[self.pos + 1..].char_indices();
        let mut end = self.code.len();
        while let Some((offset, c)) = chars.next() {
            match c {
                '\\' => {
                    chars.next();
                }
                '"' => {
                    end = self.pos + 1 + offset + 1;
                    break;
                }
                _ => {}
            }
        }
        self.push(end, Token::String);
    }

    fn at_raw_string(&self) -> bool {
        let rest = &self.code[self.pos + 1..];
        rest.trim_start_matches('#').starts_with('"')
    }

    fn raw_string(&mut self) {
        let rest = &self.code[self.pos + 1..];
        let hashes = rest.len() - rest.trim_start_matches('#').len();
        let opening = 1 + hashes + 1;
        let closing = format!("\"{}", "#".repeat(hashes));
        let end = self.code[self.pos + opening..]
            .find(&closing)
            .map_or(self.code.len(), |offset| {
                self.pos + opening + offset + closing.len()
            });
        self.push(end, Token::String);
    }

    fn char_or_lifetime(&mut self) {
        let rest = &self.code[self.pos + 1..];
        let char_len = match rest.strip_prefix('\\') {
            Some(escaped) => escaped.find('\'').map(|offset| offset + 2),
            None => rest
                .chars()
                .next()
                .filter(|c| rest[c.len_utf8()..].starts_with('\''))
                .map(char::len_utf8),
        };
        match char_len {
            Some(len) => self.push(self.pos + 1 + len + 1, Token::String),
            None => {
                let end = self.ident_end(self.pos + 1);
                self.push(end, Token::Keyword);
            }
        }
    }

    fn at_tag_open(&self) -> bool {
        let previous = self.code[..self.pos].chars().next_back();
        let after_ident = previous.is_some_and(|c| is_ident_char(c) || c == ':');
        let next = self.peek(1);
        let starts_tag = next.is_some_and(|c| c.is_ascii_alphabetic() || c == '/' || c == '>');
        !after_ident && starts_tag
    }

    fn tag_open(&mut self) {
        self.pos += 1;
        if self.peek(0) == Some('/') {
            self.pos += 1;
        }
        let end = self.ident_end(self.pos);
        if end > self.pos {
            self.push(end, Token::Tag);
        }
        self.in_tag = true;
        self.brace_depth = 0;
    }

    fn in_markup_tag(&self) -> bool {
        self.in_tag && self.brace_depth == 0
    }

    fn tag_close(&mut self, len: usize) {
        self.pos += len;
        self.in_tag = false;
    }

    fn brace(&mut self, c: char) {
        self.brace_depth = match c {
            '{' => self.brace_depth + 1,
            _ => self.brace_depth.saturating_sub(1),
        };
        self.pos += 1;
    }

    fn number(&mut self) {
        let mut end = self.pos;
        for (offset, c) in self.code[self.pos..].char_indices() {
            let continues_range = c == '.' && self.code[self.pos + offset + 1..].starts_with('.');
            if !(is_ident_char(c) || c == '.') || continues_range {
                break;
            }
            end = self.pos + offset + c.len_utf8();
        }
        self.push(end, Token::Constant);
    }

    fn ident(&mut self) {
        let end = self.ident_end(self.pos);
        let word = &self.code[self.pos..end];
        let next = self.code[end..].chars().next();
        match self.classify(word, next) {
            Some(Token::Function) if next == Some('!') => self.push(end + 1, Token::Function),
            Some(token) => self.push(end, token),
            None => self.pos = end,
        }
    }

    fn classify(&self, word: &str, next: Option<char>) -> Option<Token> {
        if self.in_markup_tag() {
            Some(Token::Attribute)
        } else if KEYWORDS.contains(&word) {
            Some(Token::Keyword)
        } else if CONSTANTS.contains(&word) {
            Some(Token::Constant)
        } else if matches!(next, Some('!' | '(')) {
            Some(Token::Function)
        } else if word.starts_with(|c: char| c.is_ascii_uppercase()) {
            Some(Token::Type)
        } else {
            None
        }
    }

    fn ident_end(&self, start: usize) -> usize {
        self.code[start..]
            .find(|c: char| !is_ident_char(c))
            .map_or(self.code.len(), |offset| start + offset)
    }

    fn peek(&self, n: usize) -> Option<char> {
        self.code[self.pos..].chars().nth(n)
    }

    fn push(&mut self, end: usize, token: Token) {
        self.tokens.push((self.pos..end, token));
        self.pos = end;
    }
}

fn is_ident_start(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

fn is_ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tokens(code: &str) -> Vec<(&str, Token)> {
        tokenize(code)
            .into_iter()
            .map(|(range, token)| (&code[range], token))
            .collect()
    }

    #[test]
    fn rust_tokens() {
        assert_eq!(
            tokens("pub fn demo(cx: &App) -> impl IntoElement { // done"),
            [
                ("pub", Token::Keyword),
                ("fn", Token::Keyword),
                ("demo", Token::Function),
                ("App", Token::Type),
                ("impl", Token::Keyword),
                ("IntoElement", Token::Type),
                ("// done", Token::Comment),
            ]
        );
    }

    #[test]
    fn literals_and_lifetimes() {
        assert_eq!(
            tokens(r#"let s: &'static str = "a \"b\""; let c = 'x'; f(1..=13., r"raw");"#),
            [
                ("let", Token::Keyword),
                ("'static", Token::Keyword),
                (r#""a \"b\"""#, Token::String),
                ("let", Token::Keyword),
                ("'x'", Token::String),
                ("f", Token::Function),
                ("1", Token::Constant),
                ("13.", Token::Constant),
                (r#"r"raw""#, Token::String),
            ]
        );
    }

    #[test]
    fn markup_tags_and_attributes() {
        assert_eq!(
            tokens(r#"markup! { <Button variant={ButtonVariant::Outline} flex>"Go"</Button> }"#),
            [
                ("markup!", Token::Function),
                ("Button", Token::Tag),
                ("variant", Token::Attribute),
                ("ButtonVariant", Token::Type),
                ("Outline", Token::Type),
                ("flex", Token::Attribute),
                (r#""Go""#, Token::String),
                ("Button", Token::Tag),
            ]
        );
    }

    #[test]
    fn generics_are_not_tags() {
        assert_eq!(
            tokens("Entity<InputState>"),
            [("Entity", Token::Type), ("InputState", Token::Type)]
        );
    }
}
