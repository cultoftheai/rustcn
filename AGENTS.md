# AGENTS.md

## Porting a component

Two project skills drive a port from end to end:

| Skill | Input | What it does |
|---|---|---|
| `rustcn-spec` | `<issue-number> [shadcn-url]` | Downloads the shadcn sources and writes a spec into the issue: every part, variant, state and example, each mapped to a rustcn API, a demo example and a test. |
| `rustcn-port` | `<issue-number \| shadcn-url>` | Implements the spec case by case in `crates/rustcn`, with tests, and adds the demo page. |
| `rustcn-batch` | `<issue-number> [<issue-number> ...]` | Runs both skills for several issues: the specs in parallel subagents, the ports in parallel worktrees. Compares every page with shadcn on screenshots and lands one commit per component on a new branch. |

How to write a component and its tests: `crates/rustcn/AGENTS.md`. How to add the demo
page: the section below.

## Documenting a component in the demo

`examples/demo` (`rustcn_demo`) is a GPUI app that recreates the
[shadcn/ui docs](https://ui.shadcn.com/docs) for the `rustcn` components: a sidebar with the
component pages, and on each page live examples with their code, usage and an API reference.
Pages are markdown files. `Alert` is the reference page: copy its structure for every new
component.

Follow the **Base UI** version of the shadcn docs only
(`https://ui.shadcn.com/docs/components/base/<component>`). Ignore the Radix UI and React Aria
versions. AI elements (`https://ui.shadcn.com/docs/ai-elements/base/<element>`) are pages built
with existing components; their page is `docs/ai-<element>.md`.

### Files

| Path | What it is |
|---|---|
| `examples/demo/docs/<component>.md` | The page, in markdown. |
| `examples/demo/src/pages.rs` | `SOURCES`: the list of pages, in sidebar order. |
| `examples/demo/src/examples/<component>_<example>.rs` | One live example per file. The app shows this file as the example's code. |
| `examples/demo/src/examples/mod.rs` | Declares the example modules and lists them in `all()`. |
| `examples/demo/src/markdown.rs` | The page parser. It defines which markdown is supported. |
| `examples/demo/src/layout/` | Rendering of the docs window. You do not need to change it to add a page. |

### Steps

1. **Read the shadcn page.** Get the page MDX and its examples from the shadcn repository
   (`shadcn-ui/ui` on GitHub):
   - `apps/v4/content/docs/components/base/<component>.mdx`: the page structure and texts.
   - `apps/v4/examples/base/<component>-<example>.tsx`: the code of each example.

   Read `crates/rustcn/src/components/<component>.rs` to learn what the rustcn component supports.

2. **Write one file per example** in `examples/demo/src/examples/`. Name the file like the
   shadcn example, with underscores: `alert-demo` becomes `alert_demo.rs`. Port the example
   with `markup!` and keep its texts. The whole file is shown to the reader, so:
   - Do not add comments. Run `cargo fmt`.
   - Import exactly what the file uses: `gpui::{...}`, `rsmarkup::prelude::*` and
     `rustcn::prelude::*`.
   - A **stateless** example is a function with the same name as the file:
     `pub fn alert_demo() -> impl IntoElement`. Take `cx: &App` as the only argument if
     it needs the theme, for example `text_color={cx.theme().muted_foreground}`.
   - A **stateful** example (checked state, input text, open dialog, timers) is a view:
     `pub struct CheckboxDemo` with
     `pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self` and `impl Render`.
     The app creates the view once and keeps it.

3. **Register each example** in `examples/demo/src/examples/mod.rs`, in alphabetical order.
   Add `mod <example>;` and an entry in `all()`:

   ```rust
   element_example!(alert_demo),          // pub fn alert_demo() -> impl IntoElement
   element_example!(separator_demo, cx),  // pub fn separator_demo(cx: &App) -> impl IntoElement
   view_example!(checkbox_demo, CheckboxDemo),
   ```

   When you add the first `view_example!`, the build warns that two lint expectations are
   unfulfilled. Remove those two `#[expect(...)]` attributes: the one on `view_example!` in
   `examples/mod.rs` and the one on `Preview::View` in `model.rs`.

4. **Write the page** in `examples/demo/docs/<component>.md`. Start from the shadcn MDX and
   keep its order and texts. The page starts with a frontmatter block:

   ```md
   ---
   title: Alert
   description: Displays a callout for user attention.
   ---
   ```

   The keys are `title`, `description` and `group`. `group` is `components` by
   default; only the Introduction and Components pages use `sections`, and the AI element
   pages use `ai-elements`. Delete the other
   shadcn keys (`base`, `component`, `links`, `featured`): unknown keys are errors.

   The body supports this markdown:

   | Markdown | Shown as |
   |---|---|
   | `<ComponentPreview name="alert_demo" />` on its own line | The live example `alert_demo` with its code. When shadcn shows the same example on several pages, or twice on one page, name the same example again: do not copy it. |
   | `## Heading` | A section heading, also listed in "On This Page" |
   | A paragraph | Text. Inline code in backticks is shown as code. |
   | A fenced code block with `rust` as its language | A code block with syntax highlighting and a copy button |
   | A table | A table, used for the API reference |
   | A `-` list, one line of text per item | A bulleted list. Items support inline code. |
   | `<Callout>`, one paragraph, `</Callout>`, each on its own lines, without blank lines | A note on a muted surface. `<Callout title="...">` adds a title. |

   Copy the layout of each shadcn preview into attributes of `<ComponentPreview>`, on the
   same line:

   | shadcn | Attribute | Preview area |
   |---|---|---|
   | `previewClassName="h-auto"` | `compact` | Fits the example, without the 288px minimum |
   | `previewClassName="h-56"` | `height="224"` | Exactly that many pixels high, so an example with `h_full` fills it |
   | `previewClassName="min-h-[560px]"` | `min-height="560"` | At least that many pixels high |
   | `p-0`, `p-6`, `px-10 pt-16 pb-8` in `previewClassName` | `padding="0"`, `padding="24"`, `padding="64 40 32"` | That padding in pixels, like the CSS shorthand, instead of 40 on every side |
   | `align="start"` or `align="end"` | `align="start"` or `align="end"` | The example at the top or the bottom |
   | `theme-blue` in `previewClassName` | `theme="blue"` | The example with the blue primary, chart and sidebar primary colors |

   Use the desktop value of responsive classes (`h-auto sm:h-72 p-6` is the default height with
   `padding="24"`). For example `<ComponentPreview name="bubble_demo" compact theme="blue" />`.

   Inside a table cell, escape a pipe as a backslash followed by a pipe, also in inline code.

   Anything else is an error: `###` headings, numbered and nested lists, links, emphasis,
   images and other HTML.
   Rewrite the text without them. To support more, extend `src/markdown.rs` and its tests.

   Keep this order: the demo `<ComponentPreview>`, `## Usage` (one code block with the `use`
   line, one with a minimal `markup!`), `## Composition` if the shadcn page has one, the
   example sections, and `## API Reference` last.

   Adapt the texts to rustcn. Write `variant={AlertVariant::Destructive}`, not
   `variant="destructive"`. Say "attribute", not "prop". The API reference documents the
   rustcn builder methods with their Rust types and defaults, not the shadcn props.

   Skip these sections:
   - `## Installation`.
   - `## RTL`.
   - Sections that need something rustcn does not have yet (sizes or slots that
     do not exist, other components that are not ported). Never fake a feature.

5. **Register the page** in `SOURCES` in `examples/demo/src/pages.rs`, and update the array
   length. Keep the component pages in alphabetical order after `introduction` and
   `components`, and the AI element pages (`ai-*`) in alphabetical order after the components, so
   the previous / next links do not jump between the groups. Do not move those two pages: `INTRODUCTION` and `COMPONENTS` are their
   indexes. The sidebar, the "Components" index page, the previous / next links and "On This
   Page" are built from the pages automatically.

6. **Verify.** All of these must pass without warnings:

   ```sh
   cargo fmt -p rustcn_demo
   cargo clippy -p rustcn_demo --all-targets
   cargo test -p rustcn_demo
   ```

   The tests parse every page, render it in light and dark mode, expand the code of every
   example, and check that every registered example is shown. A page that does
   not parse fails with its file name and the reason. Then run `cargo run -p rustcn_demo`
   and compare the page with the shadcn page side by side.
   `cargo run -p rustcn_demo -- <page> [light|dark] [section]` opens the page
   `docs/<page>.md` directly, in the given theme, scrolled to its `## <section>` heading.

### Porting tips

- The preview area centers the example, is at least 288px high, has 40px padding and a
  15px text size, unless its `<ComponentPreview>` sets `compact`, `height`, `min-height`,
  `padding` or `align`. Do not set `text_sm` on an example only to shrink inherited text:
  shadcn previews inherit 15px too. Translate the shadcn
  width classes to `max_w`: `max-w-xs` is `px(320.)`, `max-w-sm` is `px(384.)`,
  `max-w-md` is `px(448.)`.
- Tailwind classes map to GPUI style methods: `flex gap-2` becomes `flex gap_2`,
  `gap-1.5` becomes `gap_1p5`, `w-full` becomes `w_full`.
- Buttons, checkboxes and switches get their element id from their call site. Give them an
  explicit `id={("name", ix)}` when you create them in a loop.
- `Button::size` takes a `ButtonSize` and hides `Styled::size`. Use `w` and `h` to
  give a button an exact size.
- The demo never loads images from the web. When a shadcn example shows an image from a URL
  (`https://github.com/shadcn.png`), it uses a local copy in `examples/demo/assets/images/`,
  listed in `IMAGES` in `src/assets.rs`. Show it with `img("images/shadcn.jpg")`. To add
  one, download it to that folder with its real extension and add it to `IMAGES`.
- For `object-cover` with rounded corners, show `img(cover_image(source, ratio))` with the
  ratio of its box. `ObjectFit::Cover` alone paints the image past its box, and GPUI clips
  it to a rectangle, so the rounded corners are lost.
