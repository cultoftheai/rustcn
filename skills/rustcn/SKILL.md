---
name: rustcn
description: Builds desktop UIs and layouts in Rust with rustcn, the shadcn/ui components ported to GPUI, written with the rsmarkup `markup!` macro. Covers app shells, sidebars, dashboards, settings pages, forms, overlays and chat interfaces, and how to compose, style and theme them. Use when code imports `rustcn` or `rsmarkup`, when Cargo.toml depends on them, or when the user asks for a GPUI screen, page, layout or component "like shadcn" in Rust.
user-invocable: false
---

# rustcn

rustcn is a port of shadcn/ui (Base UI version, nova style) to [GPUI](https://www.gpui.rs/),
with a light and dark theme. Every component is a builder (`Button::new().variant(...)`). The
`markup!` macro of `rsmarkup` writes the builders as JSX-like markup. Build every screen from
these components and the theme tokens, the same way you would build it with shadcn/ui.

## Setup

```toml
[dependencies]
gpui = "0.2.2"
rsmarkup = "0.1.0"
rustcn = "0.2.0"
```

Every file that renders UI imports exactly these three preludes:

```rust
use gpui::{prelude::*, ...};
use rsmarkup::prelude::*;
use rustcn::prelude::*;
```

At startup, register the assets (the icons) and call `rustcn::init(cx)` once. It installs the
theme, the Geist fonts and the key bindings of the overlays and inputs. See
[layout.md](./rules/layout.md#app-bootstrap).

## Principles

1. **Start from a block.** A new screen starts as a copy of the closest ported block (see
   [Start from a Block](#start-from-a-block)), not from an empty view. The blocks have
   shadcn's proportions, data and hierarchy; screens built from scratch look plain.
2. **Use existing components first.** Check the component list below before you write a styled
   `div`. The API of a component is in its source, `rustcn/src/components/<component>.rs`.
3. **Compose, don't reinvent.** Settings page = `Tabs` + `Card` + `Field`. Dashboard =
   `SidebarProvider` + `Card` + `BarChart` + `Table`. Chat = `MessageScroller` + `Message` +
   `Bubble`.
4. **Use built-in variants and sizes before custom styles.**
   `variant={ButtonVariant::Outline}`, `size={ButtonSize::Small}`.
5. **Use theme tokens.** `cx.theme().muted_foreground`, never `rgb(0x71717a)` or
   `gpui::blue()`.
6. **The view owns the state.** Components are controlled: they show `value`, `checked` or
   `open` and report changes with a callback. Store the state in your view and call
   `cx.notify()`.

## Critical Rules

These rules are always enforced. Each links to a file with Incorrect/Correct pairs.

### Markup and state → [markup.md](./rules/markup.md)

- **One `markup!` per element tree.** Bare attributes are flags (`flex`), `name={expr}` passes
  values, `name=<Element />` fills a slot (`trigger`, `footer`, `sidebar`).
- **Text is a string literal or `{expr}`.** `<Button>"Save"</Button>`, not `<Button>Save</Button>`.
- **Controlled components.** `open={self.open}` with `on_close` or `on_open_change`;
  `value={self.value.clone()}` with `on_change`. Update the view in the callback and call
  `cx.notify()`.
- **Text inputs keep an entity.** `Entity<InputState>` and `Entity<TextareaState>` are created
  once in `new` and passed with `state={&self.name}`. Never create them in `render`.
- **Unique ids in loops.** Clickable components take their id from the call site. In a `for`
  loop give each one `id={("row", ix)}`.
- **Split long views into helper functions** that return `impl IntoElement`, one per region.

### Layout → [layout.md](./rules/layout.md)

- **The window root sets the page.** `size_full`, `bg={theme.background}`,
  `text_color={theme.foreground}`, `font_family={theme.font_sans.clone()}`, and `<Toaster />`
  once.
- **App shell = `SidebarProvider` + `Sidebar` + `SidebarInset`.** Never a hand-made side column.
- **Scrolling regions are `ScrollArea flex_1 min_h_0`** (or `MessageScroller` for a chat), and
  the content column inside a `ScrollArea` gets `flex_none`. Without `min_h_0` the region grows
  past the window; without `flex_none` its sections are squeezed and overlap.
- **A `flex_col` stretches its children.** Put buttons in a `flex gap_2` row, or use
  `items_start`, or they become full-width bars.
- **Use `flex`/`grid` with `gap_*`** for spacing between siblings, not margins on each child.
- **Wrapping text needs a known width.** A text column in a row gets `flex_1 min_w_0`.
- **Breakpoints come from the window.** Read `window.viewport_size().width`; there is no `md:`.
  A container query (`@container`) uses the width of the box: computed or measured.
- **A row that must stay on one line gets `flex_nowrap`.** GPUI measures a wrapping row at its
  narrowest: a `Breadcrumb` in a header breaks onto two lines without it.
- **A vertical `Separator` in a header goes in a `flex h_4` box**, or it sits at the top of the row.
- **Use `ResizablePanelGroup`** for split panes the user can drag.

### Styling → [styling.md](./rules/styling.md)

- **Style attributes are for layout, not looks.** `w_full`, `max_w={px(448.)}`, `mt_4` on a
  component are fine. Its colors, radius and typography come from its variant.
- **Colors, radii and text sizes come from `cx.theme()`.** No color literals.
- **No manual dark-mode colors.** The tokens switch with the theme. Use `theme.mode()` only for
  a color that is not a token.
- **`size_*` when width and height are equal.** `size_8`, not `w_8 h_8`.
- **`truncate` for one-line text** that may overflow.
- **A text style on a component replaces its own.** `text_center` on a `CardDescription`
  drops its muted color; put it on an inner `div`.
- **A centered column of wrapping text gets a pixel width**, not `w_full max_w`.
- **Blend translucent gradient stops** over the surface: `theme.card.blend(theme.primary.opacity(0.05))`.
- **Conditional styles use `.when()`** from `gpui::prelude::*`, not duplicated markup.
- **Overlays position and stack themselves.** Don't wrap `Dialog`, `Popover`, `DropdownMenu`
  or `Tooltip` in `deferred`, `anchored` or `absolute`.

### Forms and inputs → [forms.md](./rules/forms.md)

- **Forms use `FieldGroup` + `Field`.** Never a raw `div` with `Label` + `Input`.
- **`FieldSet` + `FieldLegend`** group related checkboxes, radios or sections.
- **Validation: `invalid=true` on the `Field` and on the control**, plus a `FieldError`.
  Disabled: `disabled=true` on both.
- **`InputGroup` uses `InputGroupInput`, `InputGroupTextarea` and `InputGroupButton`.** Never a
  raw `Input` or `Button` inside it, and never an absolutely positioned button over an input.
- **Option sets (2–7 choices) use `ToggleGroup`.** Don't loop `Button`s with an active variant.
- **`FieldLabel on_click` focuses its control**, like `htmlFor`.
- **`FieldSeparator` inside a card gets `content_background={theme.card}`.**

### Composition → [composition.md](./rules/composition.md)

- **Items inside their group.** `SelectItem` → `SelectGroup`, `DropdownMenuItem` →
  `DropdownMenuGroup`, `CommandItem` → `CommandGroup`, `TabsTrigger` → `TabsList`.
- **Full card composition.** `CardHeader` / `CardTitle` / `CardDescription` / `CardAction` /
  `CardContent` / `CardFooter`.
- **`Dialog`, `Sheet`, `Drawer` and `AlertDialog` always get a `title`.**
- **No popups inside a `Dialog`, `Sheet` or `Drawer`.** A `Select` or `DropdownMenu` that opens
  inside one panics GPUI. Use `RadioGroup`, `ToggleGroup` or `Switch` there.
- **Loading button = `disabled=true` + `spinner_start=<Spinner />`.** There is no `loading` setter.
- **`Avatar` always gets a `fallback`.**
- **Callouts use `Alert`, empty states use `Empty`, dividers use `Separator`, loading
  placeholders use `Skeleton`, status labels use `Badge`, notifications use
  `Toaster::add`.**

### Icons → [icons.md](./rules/icons.md)

- **Icons are `Icon::new(IconName::X)`**, the lucide set of shadcn/ui.
- **Icons in buttons use `icon_start` / `icon_end`.** An icon-only button is
  `size={ButtonSize::Icon}` with the icon as its child.
- **No sizing on icons inside components.** Components size their icons.
- **Pass `IconName` values**, not strings mapped to icons.

### Chat and messaging → [chat.md](./rules/chat.md)

- **Threads use `MessageScroller`** with a `MessageScrollerState` entity, rows use
  `MessageScrollerItem` + `Message`, surfaces use `Bubble` + `BubbleContent`.
- **Notes and dividers use `Marker`. Attachments use `Attachment`.**
- **Assistant activity uses `Trace`** with one `TraceLine` per step.
- **The prompt is an `InputGroup`** with an `InputGroupTextarea` and an `InputGroupButton`.

## Key Patterns

```rust
// Form layout: FieldGroup + Field, not div + Label.
<FieldGroup>
    <Field>
        <FieldLabel>"Email"</FieldLabel>
        <Input state={&self.email} placeholder="m@example.com" />
    </Field>
</FieldGroup>

// Validation: invalid on the Field and on the control.
<Field invalid=true>
    <FieldLabel>"Email"</FieldLabel>
    <Input state={&self.email} invalid=true />
    <FieldError>"Enter a valid email address."</FieldError>
</Field>

// Icons in buttons: icon_start / icon_end, no sizing.
<Button icon_start={IconName::Search}>"Search"</Button>

// Spacing: gap_*, not a margin on every child.
<div flex flex_col gap_4>...</div>      // correct
<div><div mb_4 />...</div>              // wrong

// Equal dimensions: size_*.
<div size_10 />                          // correct
<div w_10 h_10 />                        // wrong

// Status: Badge variants or tokens, not raw colors.
<Badge variant={BadgeVariant::Secondary}>"+20.1%"</Badge>          // correct
<div text_color={gpui::green()}>"+20.1%"</div>                     // wrong

// Controlled overlay: the view owns open (let view = cx.entity(); before markup!).
<Dialog
    open={self.open}
    title="Edit profile"
    on_close={move |_, cx| view.update(cx, |this, cx| {
        this.open = false;
        cx.notify();
    })}
>
    ...
</Dialog>
```

## Start from a Block

The blocks are complete shadcn pages rebuilt with rustcn in the rustcn repository
(`examples/blocks/src/blocks/`, on GitHub `cultoftheai/rustcn`). They are not in the
published crate. Run one with `cargo run -p rustcn_blocks -- <block> [light|dark]`.
[layout.md](./rules/layout.md#start-from-a-block) summarizes the regions and sizes of each.

| Need | Start from | Files |
|---|---|---|
| App shell with a sidebar that collapses to icons, header with a breadcrumb | `sidebar-07` | `examples/blocks/src/blocks/sidebar_07/` |
| Dashboard: inset sidebar, header, stat cards, area chart, data table | `dashboard-01` | `examples/blocks/src/blocks/dashboard_01/` |
| Data table: view tabs, column menu, selection, inline edits, paging, row drawer | `dashboard-01` data table | `examples/blocks/src/blocks/dashboard_01/data_table/` |
| Settings or any other page in an app shell | `dashboard-01` shell (`app_sidebar.rs`, `site_header`, `layout.rs`); replace `page_body` | `examples/blocks/src/blocks/dashboard_01/` |
| Login: card centered in the window | `login-01` | `examples/blocks/src/blocks/login_01/` |
| Login beside a cover image | `login-02` | `examples/blocks/src/blocks/login_02/` |
| Login with social buttons and terms, on a muted page | `login-03` | `examples/blocks/src/blocks/login_03/` |
| Login card split with an image | `login-04` | `examples/blocks/src/blocks/login_04/` |
| Email-only login | `login-05` | `examples/blocks/src/blocks/login_05/` |
| Sign up | `signup-01` | `examples/blocks/src/blocks/signup_01/` |
| Chat with an assistant | the demo `ai-chat` page | `examples/demo/src/examples/chat_demo.rs` |

Copy the whole module (the view, its helpers and its data), rename the view, and keep the
shell, sizes and paddings. Replace only the content that differs.

## Component Selection

| Need | Use |
|---|---|
| Button or action | `Button` with a `ButtonVariant`; `ButtonGroup` for joined buttons |
| Text input | `Input`, `Textarea`, `InputGroup`, `InputOtp` |
| Choice | `Select`, `Combobox`, `NativeSelect`, `RadioGroup`, `Checkbox`, `Switch`, `Slider` |
| Toggle between 2–7 options | `ToggleGroup` + `ToggleGroupItem` |
| Dates | `Calendar`; a date picker is `Popover` + `Calendar` |
| Data display | `Table`, `Card`, `Item`, `Badge`, `Avatar`, `Kbd`, `Typography` |
| Charts | `ChartContainer` + `BarChart` or `AreaChart` |
| Navigation | `Sidebar`, `NavigationMenu`, `Menubar`, `Breadcrumb`, `Tabs`, `Pagination` |
| Overlays | `Dialog` (task), `AlertDialog` (confirmation), `Sheet` (side panel), `Drawer` (bottom panel) |
| Small floating content | `Popover` (click), `HoverCard` (hover), `Tooltip` (label) |
| Menus | `DropdownMenu`, `ContextMenu`, `Menubar` |
| Command palette | `CommandDialog` with `Command` |
| Feedback | `Toaster::add`, `Alert`, `Progress`, `Skeleton`, `Spinner` |
| Layout | `SidebarProvider`, `Card`, `Separator`, `ResizablePanelGroup`, `ScrollArea`, `Accordion`, `Collapsible`, `AspectRatio`, `Carousel` |
| Empty states | `Empty` |
| Chat | `MessageScroller`, `Message`, `Bubble`, `Attachment`, `Marker`, `Trace`, `CodeBlock`, `Questionnaire` |

Not every shadcn component is ported. If a component is missing from `rustcn::prelude`, say so
and build the closest composition from existing parts. Never fake a feature (an animation, a
component) that rustcn does not have.

## Workflow

1. **Start from a block.** Pick the closest block in [Start from a Block](#start-from-a-block),
   run it, and copy its module into your app. Keep what matches the screen.
2. **Plan the regions.** Name the screen's regions (shell, header, content, panels, overlays)
   and decide which ones replace the block's content. Without a matching block, follow
   [layout.md](./rules/layout.md).
3. **Pick the components** from the table above. Map shadcn markup you know to rustcn: a
   `className` becomes style attributes, `variant="outline"` becomes
   `variant={ButtonVariant::Outline}`, a part with a fixed place (`DialogTitle`, `AlertTitle`,
   `SelectTrigger`) becomes a slot setter (`title=`, `trigger=`).
4. **Read the API before you use a component.** Open
   `rustcn/src/components/<component>.rs` (in this repository: `crates/rustcn/src/components/`)
   and read the public setters and their doc comments. Working examples of every component are
   in the demo app, `examples/demo/src/examples/<component>_<example>.rs`. Don't guess
   method names.
5. **Write the view.** One `Render` struct per screen that owns the state; helpers per region.
6. **Verify.** `cargo fmt` and `cargo clippy --all-targets` must pass without warnings. Then run
   the app and take a screenshot of every screen you changed. Compiling proves nothing about
   layout. Look for cards cut short, sections drawn over each other, buttons stretched to full
   width and text past its box. Check light and dark (`Theme::toggle(cx)`) and a narrow window.
   In the rustcn repository, register the screen in `examples/blocks/src/blocks/mod.rs` and run
   `examples/blocks/scripts/screenshot-block.sh <block> <light|dark> <out.png> [width height]`.
   To compare with a shadcn block, also run
   `node examples/blocks/scripts/screenshot-shadcn-block.mjs <block> <light|dark> <out.png>`
   and read both pictures side by side.

## Detailed References

- [rules/markup.md](./rules/markup.md): `markup!` syntax, slots, control flow, ids, views and controlled state
- [rules/layout.md](./rules/layout.md): the blocks to start from (app shell, dashboard, data table, settings, auth, chat), app bootstrap, window root, app shell, page header, scrolling, split panes, responsive layouts and container widths
- [rules/styling.md](./rules/styling.md): theme tokens, Tailwind to GPUI, spacing, text wrapping, dark mode
- [rules/forms.md](./rules/forms.md): Field, FieldSet, inputs, InputGroup, ToggleGroup, validation
- [rules/composition.md](./rules/composition.md): groups, slots, Card, overlays, Tabs, Avatar, Alert, Empty, toast, Skeleton, Badge
- [rules/icons.md](./rules/icons.md): Icon, IconName, icons in buttons and components
- [rules/chat.md](./rules/chat.md): MessageScroller, Message, Bubble, Attachment, Marker, Trace, CodeBlock, prompt input
