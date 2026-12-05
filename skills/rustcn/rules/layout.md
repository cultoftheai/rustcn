# Layout

## Contents

- App bootstrap
- Window root
- App shell with a sidebar
- Page header
- Scrolling regions
- Page recipes: dashboard, settings, auth, list and detail
- Split panes
- Grids
- Responsive layouts
- Centered and constrained content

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

Any app with navigation on the side uses `SidebarProvider`. It is a full-size row: the
`Sidebar` passed in `sidebar=` and the children (a `SidebarInset`) beside it. The view owns
`open`; cmd-b / ctrl-b and `SidebarTrigger` toggle it.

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
`Breadcrumb`, and actions pushed right with `ml_auto`.

```rust
<div flex flex_none items_center gap_2 h={px(64.)} px_4 border_b_1 border_color={theme.border}>
    <SidebarTrigger ml={px(-4.)} />
    <Separator orientation={SeparatorOrientation::Vertical} h_4 mr_2 />
    <Breadcrumb>
        <BreadcrumbItem><BreadcrumbLink>"Building Your Application"</BreadcrumbLink></BreadcrumbItem>
        <BreadcrumbSeparator />
        <BreadcrumbItem><BreadcrumbPage>"Data Fetching"</BreadcrumbPage></BreadcrumbItem>
    </Breadcrumb>
    <div ml_auto flex items_center gap_2>
        <Button variant={ButtonVariant::Outline} size={ButtonSize::Small}>"Share"</Button>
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

## Page recipes

### Dashboard

`SidebarProvider` shell, a header, then a `ScrollArea flex_1 min_h_0` around a
`flex_none flex flex_col gap_4 p_6` column: a grid of stat cards, a chart card and a table card.

```rust
fn stats() -> impl IntoElement {
    markup! {
        <div grid grid_cols={4} gap_4>
            for (label, value, delta) in STATS {
                <Card>
                    <CardHeader>
                        <CardDescription>{label}</CardDescription>
                        <CardTitle text_2xl>{value}</CardTitle>
                        <CardAction>
                            <Badge variant={BadgeVariant::Outline}>{delta}</Badge>
                        </CardAction>
                    </CardHeader>
                </Card>
            }
        </div>
    }
}
```

A chart goes in `CardContent` of its own card, with `CardTitle` and `CardDescription` above it.
A table goes in a card the same way, or alone with a toolbar row above it (`Input` filter +
`DropdownMenu` of columns, `ml_auto`) and `Pagination` below it.

### Settings

A page title, then `Tabs` with one `Card` per tab. Each card holds a `FieldGroup`; boolean
settings are horizontal fields with a `Switch`. Save buttons go in `CardFooter`.

```rust
<div flex flex_col gap_6 w_full max_w={px(672.)} mx_auto p_6>
    <div flex flex_col gap_1>
        <Typography variant={TypographyVariant::H3}>"Settings"</Typography>
        <Typography variant={TypographyVariant::Muted}>"Manage your account settings."</Typography>
    </div>
    <Tabs value={self.tab.clone()} on_change={move |tab, _, cx| view.update(cx, |this, cx| {
        this.tab = tab;
        cx.notify();
    })}>
        <TabsList>
            <TabsTrigger value="account">"Account"</TabsTrigger>
            <TabsTrigger value="notifications">"Notifications"</TabsTrigger>
        </TabsList>
        <TabsContent value="account">{self.account_card(cx)}</TabsContent>
        <TabsContent value="notifications">{self.notifications_card(cx)}</TabsContent>
    </Tabs>
</div>
```

```rust
<Card>
    <CardHeader>
        <CardTitle>"Notifications"</CardTitle>
        <CardDescription>"Choose what you want to be notified about."</CardDescription>
    </CardHeader>
    <CardContent>
        <FieldGroup>
            <Field orientation={FieldOrientation::Horizontal}>
                <FieldContent>
                    <FieldLabel>"Marketing emails"</FieldLabel>
                    <FieldDescription>"Receive emails about new products."</FieldDescription>
                </FieldContent>
                <Switch checked={self.marketing} on_change={...} />
            </Field>
        </FieldGroup>
    </CardContent>
    <CardFooter>
        <Button>"Save preferences"</Button>
    </CardFooter>
</Card>
```

For a long settings page without tabs, stack `FieldSet`s separated by `FieldSeparator` in one
`FieldGroup`.

### Auth (login, sign up)

One `Card` centered in the window. The root centers it; the card gets a fixed width.

```rust
<div size_full flex items_center justify_center p_6 bg={theme.muted}>
    <Card w={px(384.)}>
        <CardHeader>
            <CardTitle>"Login to your account"</CardTitle>
            <CardDescription>"Enter your email below to login to your account"</CardDescription>
        </CardHeader>
        <CardContent>
            <FieldGroup>
                <Field>
                    <FieldLabel>"Email"</FieldLabel>
                    <Input state={&self.email} placeholder="m@example.com" />
                </Field>
                <Field>
                    <FieldLabel>"Password"</FieldLabel>
                    <Input state={&self.password} input_type={InputType::Password} />
                </Field>
            </FieldGroup>
        </CardContent>
        <CardFooter flex_col gap_2>
            <Button w_full>"Login"</Button>
            <Button variant={ButtonVariant::Outline} w_full>"Login with Google"</Button>
        </CardFooter>
    </Card>
</div>
```

### List and detail (mail, files, issues)

A `ResizablePanelGroup`: a list panel of `Item`s with a search `InputGroup` on top, a handle,
and a detail panel. Each panel is a flex column whose list region is a `ScrollArea flex_1 min_h_0`.
Selection lives in the view; the selected row gets `variant={ItemVariant::Muted}`.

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

The same applies to showing a `Sidebar` or a `Sheet` for navigation, or a `Dialog` or a
`Drawer` for a form: decide from the width.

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
