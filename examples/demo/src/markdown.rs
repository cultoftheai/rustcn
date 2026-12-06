//! Parses the markdown pages in `docs/` into [`Page`]s.
//!
//! A page starts with a frontmatter block (`title`, `description` and an optional `group`)
//! and supports a subset of markdown: `##` headings, paragraphs and bulleted lists with inline
//! code, code blocks, tables, and the `<ComponentPreview name="..." />`, `<ComponentsList />`
//! and `<Callout>` directives on their own lines. Anything else is an error, so nothing is
//! silently dropped.

use pulldown_cmark::{Event, HeadingLevel, MetadataBlockKind, Options, Parser, Tag, TagEnd};

use crate::model::{
    Block, Example, Group, Page, PreviewAlign, PreviewHeight, PreviewLayout, Span, Table,
};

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
        Event::Start(Tag::List(None)) => parse_list(events).map(Block::List),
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

/// The items of a bulleted list, each one line of text and inline code.
fn parse_list<'a>(events: &mut impl Iterator<Item = Event<'a>>) -> Result<Vec<Vec<Span>>, String> {
    let mut items = Vec::new();
    while let Some(event) = events.next() {
        match event {
            Event::Start(Tag::Item) => items.push(parse_inline(events, TagEnd::Item)?),
            Event::End(TagEnd::List(false)) => return Ok(items),
            other => return Err(format!("unexpected {other:?} in a list")),
        }
    }
    Err("missing the end of a list".into())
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

/// `<ComponentPreview name="..." />`, `<ComponentsList />` or a `<Callout>`, alone in an
/// HTML block.
fn parse_directive(html: &str, examples: &[Example]) -> Result<Block, String> {
    if let Some(callout) = html.trim().strip_prefix("<Callout") {
        return parse_callout(callout);
    }
    let tag = html.split_whitespace().collect::<Vec<_>>().join(" ");
    if tag == "<ComponentsList />" {
        return Ok(Block::ComponentsList);
    }
    let attributes = tag
        .strip_prefix("<ComponentPreview ")
        .and_then(|rest| rest.strip_suffix(" />"))
        .ok_or_else(|| format!("unsupported HTML `{tag}`"))?;
    parse_preview(attributes, examples)
}

/// The attributes of `<ComponentPreview>`: the example `name`, and `compact`, `height`,
/// `min-height`, `padding`, `align` and `theme` for the layout of its area.
fn parse_preview(attributes: &str, examples: &[Example]) -> Result<Block, String> {
    let mut name = None;
    let mut layout = PreviewLayout::default();
    for (key, value) in parse_attributes(attributes)? {
        match (key, value) {
            ("name", Some(value)) => name = Some(value),
            ("compact", None) => layout.height = PreviewHeight::Fit,
            ("height", Some(value)) => layout.height = PreviewHeight::Exact(parse_pixels(value)?),
            ("min-height", Some(value)) => {
                layout.height = PreviewHeight::AtLeast(parse_pixels(value)?)
            }
            ("padding", Some(value)) => layout.padding = parse_padding(value)?,
            ("align", Some(value)) => layout.align = parse_align(value)?,
            ("theme", Some("blue")) => layout.blue = true,
            _ => return Err(unsupported_attribute("ComponentPreview", key, value)),
        }
    }
    let name = name.ok_or("a `<ComponentPreview>` needs a `name`")?;
    examples
        .iter()
        .find(|example| example.name == name)
        .map(|example| Block::Preview(*example, layout))
        .ok_or_else(|| format!("no example is named `{name}`"))
}

fn parse_pixels(value: &str) -> Result<f32, String> {
    value
        .parse()
        .map_err(|_| format!("`{value}` is not a number of pixels"))
}

/// One to four sizes in pixels, like the CSS `padding` shorthand.
fn parse_padding(value: &str) -> Result<[f32; 4], String> {
    let sizes = value
        .split_whitespace()
        .map(parse_pixels)
        .collect::<Result<Vec<_>, _>>()?;
    match sizes[..] {
        [all] => Ok([all; 4]),
        [vertical, horizontal] => Ok([vertical, horizontal, vertical, horizontal]),
        [top, horizontal, bottom] => Ok([top, horizontal, bottom, horizontal]),
        [top, right, bottom, left] => Ok([top, right, bottom, left]),
        _ => Err(format!("`padding=\"{value}\"` needs one to four sizes")),
    }
}

fn parse_align(value: &str) -> Result<PreviewAlign, String> {
    match value {
        "start" => Ok(PreviewAlign::Start),
        "center" => Ok(PreviewAlign::Center),
        "end" => Ok(PreviewAlign::End),
        other => Err(format!(
            "unknown align `{other}`, use `start`, `center` or `end`"
        )),
    }
}

/// `<Callout>` or `<Callout title="...">`, one paragraph, and `</Callout>`, after `<Callout`.
fn parse_callout(html: &str) -> Result<Block, String> {
    let (attributes, rest) = html
        .split_once('>')
        .ok_or("the `<Callout>` tag is not closed")?;
    let text = rest
        .trim_end()
        .strip_suffix("</Callout>")
        .ok_or("a `<Callout>` must end with `</Callout>` on its own line")?;
    let mut title = None;
    for (key, value) in parse_attributes(attributes)? {
        match (key, value) {
            ("title", Some(value)) => title = Some(value.to_string().into()),
            _ => return Err(unsupported_attribute("Callout", key, value)),
        }
    }
    Ok(Block::Callout {
        title,
        text: parse_paragraph(text)?,
    })
}

/// The spans of `text`, which must be a single paragraph.
fn parse_paragraph(text: &str) -> Result<Vec<Span>, String> {
    let text = text.lines().map(str::trim).collect::<Vec<_>>().join("\n");
    let mut events = Parser::new(&text);
    let Some(Event::Start(Tag::Paragraph)) = events.next() else {
        return Err(format!("`{text}` is not a paragraph"));
    };
    let spans = parse_inline(&mut events, TagEnd::Paragraph)?;
    match events.next() {
        None => Ok(spans),
        Some(_) => Err(format!("`{text}` is more than one paragraph")),
    }
}

/// The `key="value"` and bare `key` attributes of an HTML tag.
fn parse_attributes(mut rest: &str) -> Result<Vec<(&str, Option<&str>)>, String> {
    let mut attributes = Vec::new();
    loop {
        rest = rest.trim_start();
        if rest.is_empty() {
            return Ok(attributes);
        }
        let end = rest
            .find(|c: char| c.is_whitespace() || c == '=')
            .unwrap_or(rest.len());
        let (key, tail) = rest.split_at(end);
        if key.is_empty() {
            return Err(format!("`{rest}` is not an attribute"));
        }
        rest = match tail.strip_prefix("=\"") {
            Some(quoted) => {
                let (value, tail) = quoted
                    .split_once('"')
                    .ok_or_else(|| format!("the value of `{key}` has no closing quote"))?;
                attributes.push((key, Some(value)));
                tail
            }
            None => {
                attributes.push((key, None));
                tail
            }
        };
    }
}

fn unsupported_attribute(tag: &str, key: &str, value: Option<&str>) -> String {
    match value {
        Some(value) => format!("unsupported `<{tag}>` attribute `{key}=\"{value}\"`"),
        None => format!("unsupported `<{tag}>` attribute `{key}`"),
    }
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
                Block::Preview(EXAMPLE, PreviewLayout::default()),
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

    fn body(body: &str) -> Result<Vec<Block>, String> {
        parse(&format!("---\ntitle: T\ndescription: D\n---\n\n{body}\n")).map(|page| page.blocks)
    }

    #[test]
    fn parses_a_bulleted_list() {
        assert_eq!(
            body("- Use `ButtonGroup` for actions.\n- Use `ToggleGroup`\n  for states.").unwrap(),
            [Block::List(vec![
                vec![
                    span("Use ", false),
                    span("ButtonGroup", true),
                    span(" for actions.", false),
                ],
                vec![
                    span("Use ", false),
                    span("ToggleGroup", true),
                    span(" for states.", false),
                ],
            ])]
        );
    }

    #[test]
    fn parses_a_callout_with_an_optional_title() {
        assert_eq!(
            body("<Callout>\n  For form fields, use the `Field`\n  component.\n</Callout>")
                .unwrap(),
            [Block::Callout {
                title: None,
                text: vec![
                    span("For form fields, use the ", false),
                    span("Field", true),
                    span(" component.", false),
                ],
            }]
        );
        assert_eq!(
            body("<Callout title=\"Focus Navigation\">\n  Place the addon after the input.\n</Callout>")
                .unwrap(),
            [Block::Callout {
                title: Some("Focus Navigation".into()),
                text: vec![span("Place the addon after the input.", false)],
            }]
        );
    }

    #[test]
    fn parses_the_preview_layout() {
        let layout = |tag: &str| match body(tag).unwrap().as_slice() {
            [Block::Preview(_, layout)] => *layout,
            other => panic!("not a preview: {other:?}"),
        };
        assert_eq!(
            layout("<ComponentPreview name=\"alert_demo\" />"),
            PreviewLayout {
                height: PreviewHeight::AtLeast(288.),
                padding: [40.; 4],
                align: PreviewAlign::Center,
                blue: false,
            }
        );
        assert_eq!(
            layout("<ComponentPreview name=\"alert_demo\" compact padding=\"64 40 32\" />"),
            PreviewLayout {
                height: PreviewHeight::Fit,
                padding: [64., 40., 32., 40.],
                ..PreviewLayout::default()
            }
        );
        assert_eq!(
            layout(
                "<ComponentPreview name=\"alert_demo\" min-height=\"560\" padding=\"32\" align=\"end\" theme=\"blue\" />"
            ),
            PreviewLayout {
                height: PreviewHeight::AtLeast(560.),
                padding: [32.; 4],
                align: PreviewAlign::End,
                blue: true,
            }
        );
        assert_eq!(
            layout("<ComponentPreview name=\"alert_demo\" height=\"384\" padding=\"0 8\" />"),
            PreviewLayout {
                height: PreviewHeight::Exact(384.),
                padding: [0., 8., 0., 8.],
                ..PreviewLayout::default()
            }
        );
    }

    #[test]
    fn rejects_unknown_directive_attributes() {
        let error = |tag: &str| body(tag).unwrap_err();
        assert!(
            error("<ComponentPreview name=\"alert_demo\" theme=\"red\" />")
                .contains("theme=\"red\"")
        );
        assert!(error("<ComponentPreview name=\"alert_demo\" height=\"tall\" />").contains("tall"));
        assert!(error("<ComponentPreview name=\"alert_demo\" align=\"top\" />").contains("top"));
        assert!(error("<ComponentPreview compact />").contains("name"));
        assert!(
            error("<ComponentPreview name=\"alert_demo\" padding=\"1 2 3 4 5\" />")
                .contains("one to four")
        );
        assert!(error("<Callout icon=\"info\">\n  Text.\n</Callout>").contains("icon"));
        assert!(error("<Callout>\n  One.\n\n  Two.\n</Callout>").contains("</Callout>"));
    }

    #[test]
    fn rejects_what_it_cannot_render() {
        let page = |body: &str| parse(&format!("---\ntitle: T\ndescription: D\n---\n\n{body}\n"));
        assert!(
            page("<ComponentPreview name=\"missing\" />")
                .unwrap_err()
                .contains("missing")
        );
        assert!(
            page("1. an ordered list")
                .unwrap_err()
                .contains("unsupported")
        );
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
