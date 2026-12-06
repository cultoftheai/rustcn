# Layout

## Contents

- Start from a block: sidebar-07, dashboard-01 and its data table, settings, login and sign up, chat, list and detail
- App bootstrap
- Window root
- App shell with a sidebar
- Page header
- Scrolling regions
- Split panes
- Grids
- Responsive layouts
- Centered and constrained content

---

## Start from a block

The blocks are shadcn pages rebuilt with rustcn and checked against shadcn on screenshots. They
are in the rustcn repository, in `examples/blocks/src/blocks/<block>/` (on GitHub:
`cultoftheai/rustcn`), not in the published crate. Open one with
`cargo run -p rustcn_blocks -- <block> [light|dark] [width height]`.

Copy the module of the closest block, rename its view and keep its shell, sizes and paddings.
Replace only the content that differs. The summaries below give each block's regions; the
module has the exact values.

### sidebar-07: app shell with a sidebar that collapses to icons

`examples/blocks/src/blocks/sidebar_07/`

- `Sidebar collapsible={SidebarCollapsible::Icon}`, 256px open, 48px as icons, with a
  `SidebarRail`. Header: a team switcher (`DropdownMenu` on a large `SidebarMenuButton`).
  Content: "Platform" (`Collapsible` items with `SidebarMenuSub`) and "Projects" (per-item
  `DropdownMenu` in `action=`, hidden while collapsed). Footer: the user menu.
- `SidebarInset` > `ScrollArea flex_1 min_h_0` > a `flex_none` column at least the window
  high: the header, 64px high (48px collapsed), `px_4`: `SidebarTrigger`, a vertical
  `Separator` (`mr_2 h_4`, centered), a `Breadcrumb flex_nowrap` whose first item shows from 768px.
- Body `p_4 pt_0 gap_4`: three 16:9 boxes in a grid (one column below 768px) above a box
  that fills the rest. Replace the boxes with your content.

### dashboard-01: dashboard in an inset sidebar

`examples/blocks/src/blocks/dashboard_01/`

- `app_sidebar.rs`: `Sidebar variant={SidebarVariant::Inset}`,
  `collapsible={SidebarCollapsible::Offcanvas}`, 288px. Header: the brand button. Content:
  "Quick Create" (a primary `SidebarMenuButton`) with an outline icon button, the main links,
  "Documents" with per-item menus shown on hover, and Settings / Get Help / Search pinned down
  with `mt_auto`. Footer: the user `DropdownMenu`.
- `site_header` in `mod.rs`: 48px, `border_b_1`, `px` 16px (24px from 1024px):
  trigger, vertical `Separator` (`mx_2 h_4`), the page title in `text_base` medium.
- `SidebarInset` > `ScrollArea flex_1 min_h_0` > a `flex_none` column with `site_header` and
  `page_body`, so the header scrolls away with the page, as in shadcn.
- `page_body`: a `flex_none` column, `gap` and `py` 16px (24px from 768px). Each section has `px` 16px (24px from 1024px).
- `section_cards.rs`: four stat cards (`CardDescription`, the value in `text_2xl` /
  `text_3xl` semibold, an outline `Badge` in `CardAction`, two lines in `CardFooter`), one,
  two or four columns from the width of the main column (576px, 1024px).
- `chart_area_interactive.rs`: an `AreaChart` card with a time range `ToggleGroup`
  (a `Select` on narrow cards) in `CardAction`.
- `layout.rs`: `Layout` turns the window width and the sidebar state into the breakpoints
  and the width of the main column. See [Responsive layouts](#responsive-layouts).

### dashboard-01 data table: table with views, columns, selection and paging

`examples/blocks/src/blocks/dashboard_01/data_table/`

A toolbar (view `Tabs`, or a `Select` below a measured 896px; a "Columns" `DropdownMenu` of
`DropdownMenuCheckboxItem`s; an "Add Section" button), the `Table` in a rounded bordered box
inside `ScrollArea horizontal_scrollbar=true`, row checkboxes, inline `Input`s, a row
`DropdownMenu`, a footer with the selection count, a page size `Select` and page buttons, and
a `Drawer` with a chart and a form for the clicked row.

### Settings and other pages in an app shell

shadcn has no settings block. Start from dashboard-01:

1. Copy `mod.rs`, `app_sidebar.rs` and `layout.rs`. Rename the view, and keep the state the
   sidebar reads (`sidebar_open`, `document_menu`, `user_menu_open`).
2. Keep the breakpoints of `layout.rs` (`medium`, `large`, `padding`) and delete the card
   math you do not use; clippy reports it as dead code.
3. Set the title in `site_header`, and `is_active` on the page's `SidebarMenuButton`.
4. Replace what `page_body` returns. Keep its `flex_none` column below `site_header`, with
   `gap` and `py` 16px (24px from 768px) and `px={layout.padding()}`.

A settings body: a heading (`Typography` `H3` and `Muted`), then `Tabs max_w={px(672.)}` with
one `Card` per tab: `CardHeader`, a `FieldGroup` in `CardContent`, the save button in
`CardFooter`. Boolean settings are horizontal `Field`s with a `FieldContent` (label and
description) and a `Switch`.

### login-01 … login-05, signup-01: authentication

| Block | Module | Layout |
|---|---|---|
| `login-01` | `login_01/` | A `Card` `w_full max_w={px(384.)}` centered in the window, `p` 24px (40px from 768px). Email, password with a "Forgot your password?" link pushed right, Login, Login with Google, a sign up line. |
| `login-02` | `login_02/` | Two columns from 1024px: the logo top left and the form (`max_w={px(320.)}`, centered heading in `text_2xl` bold) in the middle; a cover image on the right, gray and dimmed in dark mode. |
| `login-03` | `login_03/` | A muted page; a column of `min(window - padding, 384px)` with the logo, a card (Apple and Google buttons, a `FieldSeparator`, email, password) and the terms with underlined links. |
| `login-04` | `login_04/` | A card `p_0`, 896px wide from 768px, split into the form (`p` 32px) and a cover image measured to keep the card's rounded corners; three icon-only social buttons; the terms below. |
| `login-05` | `login_05/` | Email only, no card: the logo, "Welcome to Acme Inc." and a sign up link, email, Login, an "Or" `FieldSeparator`, two provider buttons side by side from 640px, the terms. |
| `signup-01` | `signup_01/` | A centered card like login-01: name, email, password and confirmation, each with a `FieldDescription`, then Create Account, Sign up with Google and a sign in line. |

The modules are in `examples/blocks/src/blocks/`. login-04, login-05 and signup-01 have a
`linked_text.rs` view for text with links.

### Chat

`examples/demo/src/examples/chat_demo.rs` (the demo's `ai-chat` page): a header with a reset
button, a `MessageScroller` thread of user bubbles and assistant answers (`Trace` with reasoning
and tool lines, then the reply), an `Empty` state, and the prompt `InputGroup`. See
[chat.md](./chat.md).

### List and detail (mail, files, issues)

There is no block yet. A `ResizablePanelGroup`: a list panel of `Item`s with a search
`InputGroup` on top, a handle, and a detail panel. Each panel is a flex column whose list
region is a `ScrollArea flex_1 min_h_0`. Selection lives in the view; the selected row gets
`variant={ItemVariant::Muted}`.

---

## App bootstrap

Register the rustcn assets, call `rustcn::init` once, then open the window with your root view.

```rust
use gpui::{App, Application, WindowOptions, prelude::*};

fn main() {
    Application::new()
        .with_assets(rustcn::Assets)
        .run(|cx: &mut App| {
            rustcn::init(cx);
            cx.open_window(WindowOptions::default(), |window, cx| {
                cx.new(|cx| Workspace::new(window, cx))
            })
            .expect("failed to open the window");
            cx.activate(true);
        });
}
```

If the app has its own assets (images), serve them first and fall back to `rustcn::Assets` in
your `AssetSource::load` and `list`. Without `rustcn::Assets` every icon is blank.

---

## Window root

The root view paints the page. Components read the theme, but the page background, text color
and font are yours to set. `Toaster` renders the toasts of `Toaster::add`; put it once, last.

**Incorrect:**

```rust
<div size_full bg={gpui::white()}>
    {self.content(cx)}
</div>
```

**Correct:**

```rust
let theme = cx.theme();
markup! {
    <div
        size_full
        flex
        flex_col
        bg={theme.background}
        text_color={theme.foreground}
        font_family={theme.font_sans.clone()}
    >
        {self.content(window, cx)}
        <Toaster />
    </div>
}
```

---

## App shell with a sidebar

Any app with navigation on the side uses `SidebarProvider`. Start from the sidebar-07 or
dashboard-01 block ([Start from a block](#start-from-a-block)). It is a full-size row: the
`Sidebar` passed in `sidebar=` and the children (a `SidebarInset`) beside it. The view owns
`open`; cmd-b / ctrl-b and `SidebarTrigger` toggle it. Below 768px of window width the sidebar
takes no space and the inset fills the window: the trigger opens the sidebar as a 288px sheet,
whose open state the provider keeps itself (`open` does not change). Widths you compute from
the sidebar (see [Responsive layouts](#responsive-layouts)) leave it out there, and content you
hide while the sidebar shows only icons shows in the sheet.

**Incorrect:**

```rust
<div flex size_full>
    <div w={px(256.)} border_r_1 bg={theme.muted}>
        <Button variant={ButtonVariant::Ghost}>"Home"</Button>
        <Button variant={ButtonVariant::Ghost}>"Settings"</Button>
    </div>
    <div flex_1>{content}</div>
</div>
```

**Correct:**

```rust
<SidebarProvider
    size_full
    open={self.sidebar_open}
    on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
        this.sidebar_open = open;
        cx.notify();
    })}
    sidebar=<Sidebar collapsible={SidebarCollapsible::Icon}>
        <SidebarHeader>{self.workspace_switcher(cx)}</SidebarHeader>
        <SidebarContent>
            <SidebarGroup>
                <SidebarGroupLabel>"Platform"</SidebarGroupLabel>
                <SidebarMenu>
                    for (ix, page) in PAGES.iter().enumerate() {
                        <SidebarMenuItem>
                            <SidebarMenuButton
                                id={("nav", ix)}
                                is_active={self.page == ix}
                                tooltip={page.title}
                                on_click={cx.listener(move |this, _, _, cx| {
                                    this.page = ix;
                                    cx.notify();
                                })}
                            >
                                {Icon::new(page.icon)}
                                {page.title}
                            </SidebarMenuButton>
                        </SidebarMenuItem>
                    }
                </SidebarMenu>
            </SidebarGroup>
        </SidebarContent>
        <SidebarFooter>{self.user_menu(cx)}</SidebarFooter>
        <SidebarRail />
    </Sidebar>
>
    <SidebarInset>
        {self.header(cx)}
        {self.page_content(window, cx)}
    </SidebarInset>
</SidebarProvider>
```

- `SidebarCollapsible::Icon` collapses to icons and shows each `tooltip`.
  `SidebarCollapsible::Offcanvas` slides it away.
- `SidebarVariant::Inset` puts the inset on a rounded card; `Floating` floats the sidebar.
- Nested navigation: `Collapsible` around a `SidebarMenuItem`, with `SidebarMenuSub` +
  `SidebarMenuSubItem` + `SidebarMenuSubButton` in the `CollapsibleContent`.
- Per-item menus: `SidebarMenuItem action=<DropdownMenu ... trigger=<SidebarMenuAction>>`.
- A user or team switcher is a `DropdownMenu` whose trigger is a
  `SidebarMenuButton size={SidebarMenuButtonSize::Large}`.

---

## Page header

The header of the inset is a fixed-height row: the trigger, a vertical `Separator`, a
`Breadcrumb` or a title, and actions pushed right with `ml_auto`. Copy it from sidebar-07
(breadcrumb) or dashboard-01 (title). The vertical `Separator` gets `h_4`: with a height of its
own it is centered by the row's `items_center`; without one it stretches to the row's height.

GPUI pitfall: GPUI measures a row that can wrap at its narrowest width. `Breadcrumb` wraps
(`flex-wrap`, like shadcn's), so inside a header it breaks onto two lines. Give it `flex_nowrap`.

**Incorrect:**

```rust
<div flex flex_none items_center h={px(64.)} border_b_1 border_color={theme.border}>
    <div flex items_center gap_2 px_4>
        <SidebarTrigger ml={px(-4.)} />
        <Separator orientation={SeparatorOrientation::Vertical} h_4 mr_2 />
        <Breadcrumb>
            <BreadcrumbItem><BreadcrumbLink>"Building Your Application"</BreadcrumbLink></BreadcrumbItem>
            <BreadcrumbSeparator />
            <BreadcrumbItem><BreadcrumbPage>"Data Fetching"</BreadcrumbPage></BreadcrumbItem>
        </Breadcrumb>
    </div>
</div>
```

**Correct:**

```rust
<div flex flex_none items_center h={px(64.)} border_b_1 border_color={theme.border}>
    <div flex flex_1 items_center gap_2 px_4>
        <SidebarTrigger ml={px(-4.)} />
        <Separator orientation={SeparatorOrientation::Vertical} h_4 mr_2 />
        <Breadcrumb flex_nowrap>
            <BreadcrumbItem><BreadcrumbLink>"Building Your Application"</BreadcrumbLink></BreadcrumbItem>
            <BreadcrumbSeparator />
            <BreadcrumbItem><BreadcrumbPage>"Data Fetching"</BreadcrumbPage></BreadcrumbItem>
        </Breadcrumb>
        <div ml_auto flex items_center gap_2>
            <Button variant={ButtonVariant::Outline} size={ButtonSize::Small}>"Share"</Button>
        </div>
    </div>
</div>
```

`flex_none` keeps the header at its height when the content below is tall.

---

## Scrolling regions

GPUI does not scroll by default. A region scrolls only when its height is bounded by its
parent and it scrolls its overflow. Two rules make it work:

1. The scrolling region gets `flex_1 min_h_0` in its flex column. Without `min_h_0` it grows
   with its content and pushes the window taller.
2. The content column inside a `ScrollArea` gets `flex_none`. The `ScrollArea` viewport is a
   flex column the size of the region, so without `flex_none` the content is squeezed to the
   viewport height. Its children shrink and overlap: a grid of cards is cut to a sliver and the
   next section is painted over it.

**Incorrect:**

```rust
<div flex flex_col size_full>
    {header}
    <div flex flex_col gap_4 p_6>{..sections}</div>   // grows past the window, never scrolls
</div>

<div flex flex_col size_full>
    {header}
    <ScrollArea flex_1 min_h_0>
        <div flex flex_col gap_4 p_6>{..sections}</div>   // scrolls, but the sections are squeezed
    </ScrollArea>
</div>
```

**Correct:**

```rust
<div flex flex_col size_full>
    {header}
    <ScrollArea flex_1 min_h_0>
        <div flex_none flex flex_col gap_4 p_6>{..sections}</div>
    </ScrollArea>
</div>
```

- `ScrollArea` draws shadcn's thin scrollbars and keeps its scroll position by id. Give it
  `id=` when you create it in a loop or a helper used twice.
- `ScrollArea horizontal_scrollbar=true` scrolls sideways (wide tables, carousels of cards).
- Chat threads use `MessageScroller`, not `ScrollArea`. See [chat.md](./chat.md).
- `SidebarContent`, `SelectContent` and `CommandList` scroll by themselves. Don't wrap them in a
  `ScrollArea`.
- Long content in a `Dialog` gets its own scrolling box: `id="content"`,
  `max_h={window.viewport_size().height * 0.5}` and `overflow_y_scroll`.

---

## Split panes

Panes the user can resize are `ResizablePanelGroup` + `ResizablePanel` + `ResizableHandle`.
`default_size` is a percentage. Nest a group with `ResizableOrientation::Vertical` for a
two-axis split.

```rust
<ResizablePanelGroup orientation={ResizableOrientation::Horizontal} flex_1 min_h_0>
    <ResizablePanel default_size={30.}>{self.list(cx)}</ResizablePanel>
    <ResizableHandle with_handle=true />
    <ResizablePanel default_size={70.}>{self.detail(cx)}</ResizablePanel>
</ResizablePanelGroup>
```

A fixed side column that never resizes is a plain `div` with `w={px(...)}` and `flex_none`, or
a `Sidebar` if it is navigation.

---

## Grids

GPUI has CSS grid: `grid grid_cols={3} gap_4`, `col_span={2}`, `col_span_full`. Use it for card
grids and form rows. A one-column grid is a `flex flex_col`.

Equal columns in a row of fields: `flex gap_4` with `flex_1 min_w_0` on each `Field`.

---

## Responsive layouts

There are no `sm:` / `md:` / `lg:` prefixes. Read the window width in `render` and pick the
layout. Use the Tailwind breakpoints (640, 768, 1024, 1280 px) so the result matches shadcn.

```rust
fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    let width = window.viewport_size().width;
    let columns = if width >= px(1024.) { 4 } else if width >= px(640.) { 2 } else { 1 };
    markup! {
        <div grid grid_cols={columns} gap_4>...</div>
    }
}
```

The same applies to showing a `Dialog` or a `Drawer` for a form: decide from the width. A
`Sidebar` does it itself: below 768px it is a sheet that `SidebarTrigger` opens.

A shadcn container query (`@container`, `@xl/main:`, `@[540px]/card:`) depends on the width
of a box, not of the window. Get that width one of two ways:

- **Compute it** when the widths around the box are known. dashboard-01's `layout.rs`
  subtracts the sidebar and the inset margin from the window width (nothing below 768px), and
  derives the card columns and the card width from the result.
- **Measure it** when they are not. Keep the width in the view, read it from the bounds of
  the children after layout, and draw again when it changes. The first frame uses the window
  width. The data table of dashboard-01 and login-04 do this.

```rust
pub struct Toolbar {
    width: Option<Pixels>,
}

impl Toolbar {
    fn measure(&mut self, children: &[Bounds<Pixels>], cx: &mut Context<Self>) {
        let width = children.first().map(|bounds| bounds.size.width);
        if width != self.width {
            self.width = width;
            cx.notify();
        }
    }
}

impl Render for Toolbar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let wide = self.width.unwrap_or(window.viewport_size().width) >= px(896.);
        markup! {
            <div
                w_full
                on_children_prepainted={move |bounds, _, cx| view.update(cx, |this, cx| this.measure(&bounds, cx))}
            >
                <div flex items_center justify_between>
                    if wide {
                        "Tabs"
                    } else {
                        "Select"
                    }
                </div>
            </div>
        }
    }
}
```

---

## Children stretch across a flex column

A `flex_col` stretches its children to its full width, like CSS `align-items: stretch`. A
`Button` or `Badge` placed straight in a column becomes a full-width bar.

**Incorrect:**

```rust
<div flex flex_col gap_4>
    <Alert title="Saved" />
    <Button>"Continue"</Button>          // spans the whole column
</div>
```

**Correct:**

```rust
<div flex flex_col gap_4>
    <Alert title="Saved" />
    <div flex gap_2>
        <Button>"Continue"</Button>
    </div>
</div>
```

Put buttons in a row (`flex gap_2`, `justify_end` for dialogs and forms), or give the column
`items_start` when no child needs the full width. `w_full` on a button is for the cases that want
it (login card, mobile footer).

---

## Centered and constrained content

- Content pages: `w_full max_w={px(...)} mx_auto`. Tailwind widths: `max-w-sm` 384px,
  `max-w-md` 448px, `max-w-lg` 512px, `max-w-xl` 576px, `max-w-2xl` 672px, `max-w-4xl` 896px,
  `max-w-6xl` 1152px.
- Centered in the window: the parent gets `size_full flex items_center justify_center`.
- Overlays (`Dialog`, `Sheet`, `Popover`) center or anchor themselves. Place them anywhere in
  the view, usually next to their trigger.
