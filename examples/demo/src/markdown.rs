//! Parses the markdown pages in `docs/` into [`Page`]s.
//!
//! A page starts with a frontmatter block (`title`, `description` and an optional `group`)
//! and supports a subset of markdown: `##` headings, paragraphs with inline code, code
//! blocks, tables, and the `<ComponentPreview name="..." />` and `<ComponentsList />`
//! directives on their own lines. Anything else is an error, so nothing is silently dropped.

use pulldown_cmark::{Event, HeadingLevel, MetadataBlockKind, Options, Parser, Tag, TagEnd};

use crate::model::{Block, Example, Group, Page, Span, Table};

/// Parses a page; `examples` are the examples `<ComponentPreview>` can name.
pub fn parse_page(source: &str, examples: &[Example]) -> Result<Page, String> {
    let options = Options::ENABLE_TABLES | Options::ENABLE_YAML_STYLE_METADATA_BLOCKS;
    let mut events = Parser::new_ext(source, options);
    let frontmatter = parse_frontmatter(&mut events)?;
    let mut blocks = Vec::new();
    while let Some(event) = events.next() {
        blocks.push(parse_block(event, &mut events, examples)?);
    }
    Ok(Page {
        title: frontmatter.title.into(),
        description: frontmatter.description.into(),
        group: frontmatter.group,
        blocks,
    })
}

struct Frontmatter {
    title: String,
    description: String,
    group: Group,
}

fn parse_frontmatter<'a>(
    events: &mut impl Iterator<Item = Event<'a>>,
) -> Result<Frontmatter, String> {
    let Some(Event::Start(Tag::MetadataBlock(_))) = events.next() else {
        return Err("a page must start with a --- frontmatter block".into());
    };
    let text = collect_text(events, TagEnd::MetadataBlock(MetadataBlockKind::YamlStyle))?;
    let mut title = None;
    let mut description = None;
    let mut group = Group::Components;
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let (key, value) = line
            .split_once(':')
            .ok_or_else(|| format!("frontmatter line `{line}` is not `key: value`"))?;
        let value = value.trim().to_string();
        match key.trim() {
            "title" => title = Some(value),
            "description" => description = Some(value),
            "group" => group = parse_group(&value)?,
            other => return Err(format!("unknown frontmatter key `{other}`")),
        }
    }
    Ok(Frontmatter {
        title: title.ok_or("the frontmatter needs a `title`")?,
        description: description.ok_or("the frontmatter needs a `description`")?,
        group,
    })
}

fn parse_group(value: &str) -> Result<Group, String> {
    match value {
        "sections" => Ok(Group::Sections),
        "components" => Ok(Group::Components),
        "ai-elements" => Ok(Group::AiElements),
        other => Err(format!(
            "unknown group `{other}`, use `sections`, `components` or `ai-elements`"
        )),
    }
}

fn parse_block<'a>(
    event: Event<'a>,
    events: &mut impl Iterator<Item = Event<'a>>,
    examples: &[Example],
) -> Result<Block, String> {
    match event {
        Event::Start(Tag::Heading {
            level: HeadingLevel::H2,
            ..
        }) => {
            let spans = parse_inline(events, TagEnd::Heading(HeadingLevel::H2))?;
            Ok(Block::Heading(plain_text(&spans).into()))
        }
        Event::Start(Tag::Paragraph) => parse_inline(events, TagEnd::Paragraph).map(Block::Text),
        Event::Start(Tag::CodeBlock(_)) => {
            let code = collect_text(events, TagEnd::CodeBlock)?;
            Ok(Block::Code(code.trim_end().to_string().into()))
        }
        Event::Start(Tag::Table(_)) => parse_table(events).map(Block::Table),
        Event::Start(Tag::HtmlBlock) => {
            let html = collect_text(events, TagEnd::HtmlBlock)?;
            parse_directive(&html, examples)
        }
        other => Err(format!("unsupported markdown: {other:?}")),
    }
}

/// Text and inline code up to `end`; soft line breaks become spaces.
fn parse_inline<'a>(
    events: &mut impl Iterator<Item = Event<'a>>,
    end: TagEnd,
) -> Result<Vec<Span>, String> {
    let mut spans = Vec::new();
    for event in events.by_ref() {
        match event {
            Event::End(tag) if tag == end => return Ok(spans),
            Event::Text(text) => push_span(&mut spans, &text, false),
            Event::SoftBreak => push_span(&mut spans, " ", false),
            Event::Code(code) => push_span(&mut spans, &code, true),
            other => return Err(format!("unsupported inline markdown: {other:?}")),
        }
    }
    Err(format!("missing the end of {end:?}"))
}

/// Appends `text`, merging it into the last span when both have the same style.
fn push_span(spans: &mut Vec<Span>, text: &str, code: bool) {
    match spans.last_mut() {
        Some(last) if last.code == code => last.text.push_str(text),
        _ => spans.push(Span {
            text: text.to_string(),
            code,
        }),
    }
}

fn plain_text(spans: &[Span]) -> String {
    spans.iter().map(|span| span.text.as_str()).collect()
}

/// The raw text up to `end`, as in code blocks, HTML blocks and the frontmatter.
fn collect_text<'a>(
    events: &mut impl Iterator<Item = Event<'a>>,
    end: TagEnd,
) -> Result<String, String> {
    let mut text = String::new();
    for event in events.by_ref() {
        match event {
            Event::End(tag) if tag == end => return Ok(text),
            Event::Text(part) | Event::Html(part) => text.push_str(&part),
            other => return Err(format!("unexpected {other:?} in {end:?}")),
        }
    }
    Err(format!("missing the end of {end:?}"))
}

fn parse_table<'a>(events: &mut impl Iterator<Item = Event<'a>>) -> Result<Table, String> {
    let mut rows: Vec<Vec<Vec<Span>>> = Vec::new();
    while let Some(event) = events.next() {
        match event {
            Event::Start(Tag::TableHead | Tag::TableRow) => rows.push(Vec::new()),
            Event::Start(Tag::TableCell) => {
                let cell = parse_inline(events, TagEnd::TableCell)?;
                rows.last_mut()
                    .ok_or("a table cell outside of a row")?
                    .push(cell);
            }
            Event::End(TagEnd::TableHead | TagEnd::TableRow) => {}
            Event::End(TagEnd::Table) => {
                let mut rows = rows.into_iter();
                let header = rows.next().ok_or("a table without a header")?;
                return Ok(Table {
                    header,
                    rows: rows.collect(),
                });
            }
            other => return Err(format!("unexpected {other:?} in a table")),
        }
    }
    Err("missing the end of a table".into())
}

/// `<ComponentPreview name="..." />` or `<ComponentsList />`, alone in an HTML block.
fn parse_directive(html: &str, examples: &[Example]) -> Result<Block, String> {
    let tag = html.split_whitespace().collect::<Vec<_>>().join(" ");
    if tag == "<ComponentsList />" {
        return Ok(Block::ComponentsList);
    }
    let name = tag
        .strip_prefix("<ComponentPreview name=\"")
        .and_then(|rest| rest.strip_suffix("\" />"))
        .ok_or_else(|| format!("unsupported HTML `{tag}`"))?;
    examples
        .iter()
        .find(|example| example.name == name)
        .copied()
        .map(Block::Preview)
        .ok_or_else(|| format!("no example is named `{name}`"))
}

#[cfg(test)]
mod tests {
    use gpui::{Empty, IntoElement};

    use super::*;
    use crate::model::Preview;

    const EXAMPLE: Example = Example {
        name: "alert_demo",
        source: "",
        preview: Preview::Element(|_, _| Empty.into_any_element()),
    };

    fn span(text: &str, code: bool) -> Span {
        Span {
            text: text.into(),
            code,
        }
    }

    fn parse(source: &str) -> Result<Page, String> {
        parse_page(source, &[EXAMPLE])
    }

    #[test]
    fn parses_a_page() {
        let page = parse(
            r#"---
title: Alert
description: Displays a callout.
---

<ComponentPreview name="alert_demo" />

## Usage

Use `variant` to
change the style.

```rust
use rustcn::Alert;
```

| Prop | Type |
|---|---|
| `variant` | `A \| B` |
"#,
        )
        .unwrap();
        assert_eq!(page.title, "Alert");
        assert_eq!(page.description, "Displays a callout.");
        assert_eq!(page.group, Group::Components);
        assert_eq!(
            page.blocks,
            [
                Block::Preview(EXAMPLE),
                Block::Heading("Usage".into()),
                Block::Text(vec![
                    span("Use ", false),
                    span("variant", true),
                    span(" to change the style.", false),
                ]),
                Block::Code("use rustcn::Alert;".into()),
                Block::Table(Table {
                    header: vec![vec![span("Prop", false)], vec![span("Type", false)]],
                    rows: vec![vec![vec![span("variant", true)], vec![span("A | B", true)]]],
                }),
            ]
        );
    }

    #[test]
    fn parses_the_group_and_components_list() {
        let page = parse("---\ntitle: Components\ndescription: All.\ngroup: sections\n---\n\n<ComponentsList />\n").unwrap();
        assert_eq!(page.group, Group::Sections);
        assert_eq!(page.blocks, [Block::ComponentsList]);
    }

    #[test]
    fn parses_the_ai_elements_group() {
        let page =
            parse("---\ntitle: Plan\ndescription: Steps.\ngroup: ai-elements\n---\n").unwrap();
        assert_eq!(page.group, Group::AiElements);
    }

    #[test]
    fn rejects_what_it_cannot_render() {
        let page = |body: &str| parse(&format!("---\ntitle: T\ndescription: D\n---\n\n{body}\n"));
        assert!(
            page("<ComponentPreview name=\"missing\" />")
                .unwrap_err()
                .contains("missing")
        );
        assert!(page("- a list").unwrap_err().contains("unsupported"));
        assert!(
            page("Some *emphasis*.")
                .unwrap_err()
                .contains("unsupported")
        );
        assert!(page("### Level three").unwrap_err().contains("unsupported"));
        assert!(
            parse("## No frontmatter")
                .unwrap_err()
                .contains("frontmatter")
        );
        assert!(
            parse("---\ntitle: T\n---\n")
                .unwrap_err()
                .contains("description")
        );
        assert!(
            parse("---\ntitle: T\ndescription: D\nbase: base\n---\n")
                .unwrap_err()
                .contains("base")
        );
    }
}
