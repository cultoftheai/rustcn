//! The documents data table of dashboard-01: view tabs, a paginated table of document
//! sections with selection, hidden columns, inline edits and a row drawer.

mod columns;
mod data;
mod paging;
mod rows;
mod viewer;

use std::{cell::Cell, collections::HashSet, ops::Range, rc::Rc};

use gpui::{
    App, Bounds, Context, Div, Entity, FontWeight, IntoElement, KeyBinding, Pixels, Render,
    SharedString, Window, div, prelude::*, px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use columns::{Column, min_width};
use data::{DOCUMENTS, Document};
use paging::{page_count, page_rows};
use viewer::Viewer;

gpui::actions!(data_table, [SubmitCell]);

/// The key context of an inline cell input, where Enter submits it like a form.
const FORM_CONTEXT: &str = "DataTableForm";
/// `@4xl/main`: from this table width, the views are tabs instead of a select.
const TABS_MIN_WIDTH: Pixels = px(896.);
/// The `md` breakpoint.
const MD: Pixels = px(768.);
/// The `lg` breakpoint.
const LG: Pixels = px(1024.);
const PAGE_SIZES: [usize; 5] = [10, 20, 30, 40, 50];
/// The views: value, label and the count shown in a badge.
const VIEWS: [(&str, &str, Option<&str>); 4] = [
    ("outline", "Outline", None),
    ("past-performance", "Past Performance", Some("3")),
    ("key-personnel", "Key Personnel", Some("2")),
    ("focus-documents", "Focus Documents", None),
];

/// The table alone in a window, with the vertical padding of the dashboard page.
pub struct DataTableBlock {
    table: Entity<DataTable>,
}

impl DataTableBlock {
    /// Creates the table.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            table: cx.new(|cx| DataTable::new(window, cx)),
        }
    }
}

impl Render for DataTableBlock {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let padding = if window.viewport_size().width >= MD {
            px(24.)
        } else {
            px(16.)
        };
        markup! {
            <ScrollArea size_full>
                <div flex_none py={padding}>{self.table.clone()}</div>
            </ScrollArea>
        }
    }
}

/// The documents data table. It fills the width of its parent and pads its content like the
/// dashboard page (`px-4 lg:px-6`).
pub struct DataTable {
    view: SharedString,
    selected: HashSet<usize>,
    hidden: HashSet<Column>,
    page: usize,
    page_size: usize,
    targets: Vec<Entity<InputState>>,
    limits: Vec<Entity<InputState>>,
    reviewers: Vec<Option<SharedString>>,
    columns_open: bool,
    open_menu: Option<usize>,
    viewer: Viewer,
    width: Rc<Cell<Option<Pixels>>>,
}

impl DataTable {
    /// Creates the table on the first page of the outline view.
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.bind_keys([KeyBinding::new("enter", SubmitCell, Some(FORM_CONTEXT))]);
        Self {
            view: VIEWS[0].0.into(),
            selected: HashSet::new(),
            hidden: HashSet::new(),
            page: 0,
            page_size: PAGE_SIZES[0],
            targets: inputs(|document| document.target, cx),
            limits: inputs(|document| document.limit, cx),
            reviewers: vec![None; DOCUMENTS.len()],
            columns_open: false,
            open_menu: None,
            viewer: Viewer::new(cx),
            width: Rc::default(),
        }
    }

    /// A handler that applies `apply` to the table and redraws it.
    fn update<T: 'static>(
        view: &Entity<Self>,
        apply: impl Fn(&mut Self, T) + 'static,
    ) -> impl Fn(T, &mut Window, &mut App) + 'static {
        let view = view.clone();
        move |value, _, cx| {
            view.update(cx, |this, cx| {
                apply(this, value);
                cx.notify();
            })
        }
    }

    fn page_range(&self) -> Range<usize> {
        page_rows(self.page, self.page_size, DOCUMENTS.len())
    }

    fn page_count(&self) -> usize {
        page_count(DOCUMENTS.len(), self.page_size)
    }

    fn visible_columns(&self) -> Vec<Column> {
        Column::ALL
            .into_iter()
            .filter(|column| !self.hidden.contains(column))
            .collect()
    }

    fn select(&mut self, ids: &[usize], checked: bool) {
        for id in ids {
            if checked {
                self.selected.insert(*id);
            } else {
                self.selected.remove(id);
            }
        }
    }

    fn set_visible(&mut self, column: Column, visible: bool) {
        if visible {
            self.hidden.remove(&column);
        } else {
            self.hidden.insert(column);
        }
    }

    /// Changes the page size and keeps the first row of the page on the new page.
    fn set_page_size(&mut self, page_size: usize) {
        self.page = self.page * self.page_size / page_size;
        self.page_size = page_size;
    }

    fn toolbar(&self, width: Pixels, lg: bool, inset: Pixels, cx: &mut Context<Self>) -> Div {
        markup! {
            <div flex items_center justify_between px={inset}>
                if width >= TABS_MIN_WIDTH {
                    {self.view_tabs(cx)}
                } else {
                    {self.view_select(cx)}
                }
                <div flex items_center gap_2>
                    {self.columns_menu(cx)}
                    <Button variant={ButtonVariant::Outline} size={ButtonSize::Small} icon_start={IconName::Plus}>
                        if lg {
                            "Add Section"
                        }
                    </Button>
                </div>
            </div>
        }
    }

    fn view_tabs(&self, cx: &mut Context<Self>) -> Tabs {
        let view = cx.entity();
        let badge = cx.theme().muted_foreground.opacity(0.3);
        markup! {
            <Tabs value={self.view.clone()} on_change={Self::update(&view, |this, value| this.view = value)}>
                <TabsList>
                    for (value, label, count) in VIEWS {
                        <TabsTrigger value={value}>
                            {label}
                            if let Some(count) = count {
                                <Badge variant={BadgeVariant::Secondary} size_5 px_1 bg={badge}>{count}</Badge>
                            }
                        </TabsTrigger>
                    }
                </TabsList>
            </Tabs>
        }
    }

    fn view_select(&self, cx: &mut Context<Self>) -> Select {
        let view = cx.entity();
        markup! {
            <Select
                value={Some(self.view.clone())}
                on_change={Self::update(&view, |this, value: Option<SharedString>| {
                    if let Some(value) = value {
                        this.view = value;
                    }
                })}
                trigger=<SelectTrigger size={SelectSize::Small} />
            >
                <SelectContent>
                    <SelectGroup>
                        for (value, label, _) in VIEWS {
                            <SelectItem value={value}>{label}</SelectItem>
                        }
                    </SelectGroup>
                </SelectContent>
            </Select>
        }
    }

    fn columns_menu(&self, cx: &mut Context<Self>) -> DropdownMenu {
        let view = cx.entity();
        markup! {
            <DropdownMenu
                open={self.columns_open}
                on_open_change={Self::update(&view, |this, open| this.columns_open = open)}
                trigger=<Button
                    variant={ButtonVariant::Outline}
                    size={ButtonSize::Small}
                    icon_start={IconName::Columns3}
                    icon_end={IconName::ChevronDown}
                    expanded={self.columns_open}
                >
                    "Columns"
                </Button>
            >
                <DropdownMenuContent align={DropdownMenuAlign::End} w={px(128.)}>
                    <DropdownMenuGroup>
                        for (ix, column) in Column::ALL.into_iter().enumerate() {
                            <DropdownMenuCheckboxItem
                                id={("column", ix)}
                                checked={!self.hidden.contains(&column)}
                                on_change={Self::update(&view, move |this, visible| this.set_visible(column, visible))}
                            >
                                {column.label()}
                            </DropdownMenuCheckboxItem>
                        }
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        }
    }

    fn panels(
        &self,
        width: Pixels,
        lg: bool,
        inset: Pixels,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Tabs {
        let radius = cx.theme().radius_lg;
        let border = cx.theme().border;
        let placeholder_height = (width - inset * 2.) * (9. / 16.);
        markup! {
            <Tabs value={self.view.clone()}>
                <TabsContent value="outline" relative flex flex_col gap_4 px={inset}>
                    {self.table(window, cx)}
                    {self.footer(lg, cx)}
                </TabsContent>
                for (value, _, _) in VIEWS.into_iter().skip(1) {
                    <TabsContent value={value} flex flex_col px={inset}>
                        <div w_full h={placeholder_height} rounded={radius} border_1 border_dashed border_color={border} />
                    </TabsContent>
                }
            </Tabs>
        }
    }

    fn table(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let radius = cx.theme().radius_lg;
        let border = cx.theme().border;
        markup! {
            <div overflow_hidden rounded={radius} border_1 border_color={border}>
                <ScrollArea horizontal_scrollbar=true>
                    <Table flex_none min_w={min_width(&self.hidden)}>
                        {self.header(cx)}
                        {self.body(window, cx)}
                    </Table>
                </ScrollArea>
            </div>
        }
    }

    fn footer(&self, lg: bool, cx: &mut Context<Self>) -> Div {
        let text_sm = cx.theme().text_sm;
        let muted_foreground = cx.theme().muted_foreground;
        let pages = self.page_count();
        let first = self.page == 0;
        let last = self.page + 1 >= pages;
        markup! {
            <div flex items_center justify_between px_4>
                if lg {
                    <div flex flex_1 text_size={text_sm} text_color={muted_foreground}>
                        {format!("{} of {} row(s) selected.", self.selected.len(), DOCUMENTS.len())}
                    </div>
                }
                <div flex items_center gap_8 when={!lg, |row| row.flex_1().justify_between()}>
                    if lg {
                        <div flex items_center gap_2>
                            <Label text_size={text_sm} font_weight={FontWeight::MEDIUM}>"Rows per page"</Label>
                            {self.page_size_select(cx)}
                        </div>
                    }
                    <div flex items_center justify_center text_size={text_sm} font_weight={FontWeight::MEDIUM}>
                        {format!("Page {} of {pages}", self.page + 1)}
                    </div>
                    <div flex items_center gap_2>
                        if lg {
                            {self.page_button("first-page", IconName::ChevronsLeft, first, 0, cx)}
                        }
                        {self.page_button("previous-page", IconName::ChevronLeft, first, self.page.saturating_sub(1), cx)}
                        {self.page_button("next-page", IconName::ChevronRight, last, self.page + 1, cx)}
                        if lg {
                            {self.page_button("last-page", IconName::ChevronsRight, last, pages - 1, cx)}
                        }
                    </div>
                </div>
            </div>
        }
    }

    fn page_size_select(&self, cx: &mut Context<Self>) -> Select {
        let view = cx.entity();
        markup! {
            <Select
                value={Some(SharedString::from(self.page_size.to_string()))}
                on_change={Self::update(&view, |this, value: Option<SharedString>| {
                    if let Some(size) = value.and_then(|value| value.parse().ok()) {
                        this.set_page_size(size);
                    }
                })}
                trigger=<SelectTrigger size={SelectSize::Small} w={px(80.)} />
            >
                <SelectContent>
                    <SelectGroup>
                        for size in PAGE_SIZES {
                            <SelectItem value={size.to_string()}>{size.to_string()}</SelectItem>
                        }
                    </SelectGroup>
                </SelectContent>
            </Select>
        }
    }

    fn page_button(
        &self,
        id: &'static str,
        icon: IconName,
        disabled: bool,
        page: usize,
        cx: &mut Context<Self>,
    ) -> Button {
        markup! {
            <Button
                id={id}
                variant={ButtonVariant::Outline}
                size={ButtonSize::Icon}
                {disabled}
                on_click={cx.listener(move |this, _, _, cx| {
                    this.page = page;
                    cx.notify();
                })}
            >
                {Icon::new(icon)}
            </Button>
        }
    }
}

impl Render for DataTable {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = window.viewport_size().width;
        let lg = viewport >= LG;
        let inset = if lg { px(24.) } else { px(16.) };
        let width = self.width.get().unwrap_or(viewport);
        let measured = self.width.clone();
        markup! {
            <div
                w_full
                flex
                flex_col
                justify_start
                gap_6
                on_children_prepainted={move |bounds, window, _| remember_width(&measured, &bounds, window)}
            >
                {self.toolbar(width, lg, inset, cx)}
                {self.panels(width, lg, inset, window, cx)}
                {self.viewer(window, cx)}
            </div>
        }
    }
}

/// One input per document, holding the value `value` reads from it.
fn inputs(
    value: fn(&Document) -> &'static str,
    cx: &mut Context<DataTable>,
) -> Vec<Entity<InputState>> {
    DOCUMENTS
        .iter()
        .map(|document| {
            cx.new(|cx| {
                let mut state = InputState::new(cx);
                state.set_text(value(document), cx);
                state
            })
        })
        .collect()
}

/// Keeps the width of the table, which its container query reads, from the bounds of its
/// first child, and draws again when it changed.
fn remember_width(width: &Cell<Option<Pixels>>, children: &[Bounds<Pixels>], window: &mut Window) {
    let measured = children.first().map(|bounds| bounds.size.width);
    if measured.is_some() && measured != width.get() {
        width.set(measured);
        window.refresh();
    }
}
