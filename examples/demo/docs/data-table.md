---
title: Data Table
description: Powerful table and datagrids built using the Table component.
---

<ComponentPreview name="data_table_demo" compact padding="40 32" align="start" />

## Introduction

Every data table or datagrid I've created has been unique. They all behave differently, have specific sorting and filtering requirements, and work with different data sources.

It doesn't make sense to combine all of these variations into a single component. If we do that, we'll lose the flexibility that headless UI provides.

So instead of a data-table component, I thought it would be more helpful to provide a guide on how to build your own.

We'll start with the basic `Table` component and build a complex data table from scratch.

Tip: If you find yourself using the same table in multiple places in your app, you can always extract it into a reusable view.

## Table of Contents

This guide will show you how to use the `Table` component and plain Rust to build your own custom data table. We'll cover the following topics: basic table, cell formatting, row actions, pagination, sorting, filtering, visibility and row selection.

## Prerequisites

We are going to build a table to show recent payments. Here's what our data looks like:

```rust
#[derive(Clone, Copy)]
enum PaymentStatus {
    Pending,
    Processing,
    Success,
    Failed,
}

#[derive(Clone, Copy)]
struct Payment {
    id: &'static str,
    amount: f64,
    status: PaymentStatus,
    email: &'static str,
}

const PAYMENTS: [Payment; 2] = [
    Payment {
        id: "728ed52f",
        amount: 100.,
        status: PaymentStatus::Pending,
        email: "m@example.com",
    },
    Payment {
        id: "489e1d42",
        amount: 125.,
        status: PaymentStatus::Processing,
        email: "example@gmail.com",
    },
    // ...
];
```

## Basic Table

Let's start by building a basic table.

First, we'll create a view that holds the payments.

```rust
pub struct DataTableDemo {
    filter: Entity<InputState>,
    sorting: Option<SortOrder>,
    page: usize,
    selected: HashSet<&'static str>,
    visible: [bool; 3],
    columns_open: bool,
    open_menu: Option<usize>,
    _filter_changes: Subscription,
}

impl DataTableDemo {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        let filter = cx.new(InputState::new);
        let filter_changes = cx.subscribe(&filter, |this, _, _: &InputEvent, cx| {
            this.page = 0;
            cx.notify();
        });
        Self {
            filter,
            sorting: None,
            page: 0,
            selected: HashSet::new(),
            visible: [true; 3],
            columns_open: false,
            open_menu: None,
            _filter_changes: filter_changes,
        }
    }
}
```

Next, we'll render the rows with the `Table` component.

```rust
impl Render for DataTableDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = self.rows(cx);
        let page = self.page_rows(&rows);
        let radius = cx.theme().radius_md;
        let border = cx.theme().border;
        markup! {
            <div w_full flex flex_col>
                {self.toolbar(cx)}
                <div overflow_hidden rounded={radius} border_1 border_color={border}>
                    <Table>
                        {self.header(&page, cx)}
                        {self.body(&page, cx)}
                    </Table>
                </div>
                {self.footer(&rows, cx)}
            </div>
        }
    }
}
```

```rust
fn body(&self, page: &[Payment], cx: &mut Context<Self>) -> TableBody {
    markup! {
        <TableBody>
            for (ix, payment) in page.iter().enumerate() {
                {self.row(ix, payment, cx)}
            }
            if page.is_empty() {
                <TableRow>
                    <TableCell h={px(96.)} justify_center>"No results."</TableCell>
                </TableRow>
            }
        </TableBody>
    }
}

fn row(&self, ix: usize, payment: &Payment, cx: &mut Context<Self>) -> TableRow {
    let view = cx.entity();
    let id = payment.id;
    let selected = self.selected.contains(id);
    markup! {
        <TableRow id={("payment", ix)} {selected}>
            <TableCell w={px(24.)}>
                <Checkbox
                    id={("select", ix)}
                    checked={selected}
                    on_change={Self::update(&view, move |this, checked| this.select(&[id], checked))}
                />
            </TableCell>
            if self.visible[STATUS] {
                <TableCell>{payment.status.label()}</TableCell>
            }
            if self.visible[EMAIL] {
                <TableCell min_w={px(224.)}>{payment.email.to_lowercase()}</TableCell>
            }
            if self.visible[AMOUNT] {
                <TableCell justify_end font_weight={FontWeight::MEDIUM}>
                    {format!("${:.2}", payment.amount)}
                </TableCell>
            }
            <TableCell w={px(40.)}>{self.actions(ix, id, cx)}</TableCell>
        </TableRow>
    }
}
```

Note: The header row and the cells are where you define the core of what your table will look like. They define the data that will be displayed and how it will be formatted.

Finally, we'll show our view in a window.

```rust
cx.new(|cx| DataTableDemo::new(window, cx))
```

## Cell Formatting

Let's format the amount cell to display the dollar amount. We'll also align the cell to the right.

Update the header and the cell of amount as follows:

```rust
if self.visible[AMOUNT] {
    <TableHead justify_end>"Amount"</TableHead>
}

if self.visible[AMOUNT] {
    <TableCell justify_end font_weight={FontWeight::MEDIUM}>
        {format!("${:.2}", payment.amount)}
    </TableCell>
}
```

You can use the same approach to format other cells and headers.

## Row Actions

Let's add row actions to our table. We'll use a `DropdownMenu` component for this.

Add a last cell to each row. It holds a `DropdownMenu` component.

```rust
<TableCell w={px(40.)}>{self.actions(ix, id, cx)}</TableCell>

fn actions(&self, ix: usize, id: &'static str, cx: &mut Context<Self>) -> DropdownMenu {
    let view = cx.entity();
    let open = self.open_menu == Some(ix);
    markup! {
        <DropdownMenu
            id={("actions", ix)}
            {open}
            on_open_change={Self::update(&view, move |this, open| {
                if open {
                    this.open_menu = Some(ix);
                } else if this.open_menu == Some(ix) {
                    this.open_menu = None;
                }
            })}
            trigger=<Button
                id={("actions-trigger", ix)}
                variant={ButtonVariant::Ghost}
                size={ButtonSize::IconExtraSmall}
                expanded={open}
            >
                {Icon::new(IconName::Ellipsis)}
            </Button>
        >
            <DropdownMenuContent align={DropdownMenuAlign::End} w={px(176.)}>
                <DropdownMenuGroup>
                    <DropdownMenuLabel>"Actions"</DropdownMenuLabel>
                    <DropdownMenuItem
                        on_select={move |_, cx| cx.write_to_clipboard(ClipboardItem::new_string(id.to_string()))}
                    >
                        "Copy payment ID"
                    </DropdownMenuItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuItem>"View customer"</DropdownMenuItem>
                    <DropdownMenuItem>"View payment details"</DropdownMenuItem>
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
```

You can access the payment of the row in the handlers of the menu items. Use this to handle actions for your row eg. use the `id` to make a DELETE call to your API.

## Pagination

Next, we'll add pagination to our table.

We show the rows in pages of 10.

```rust
const PAGE_SIZE: usize = 10;

fn page_rows(&self, rows: &[Payment]) -> Vec<Payment> {
    rows.iter()
        .skip(self.page * PAGE_SIZE)
        .take(PAGE_SIZE)
        .copied()
        .collect()
}
```

We can add pagination controls to our table using the `Button` component and a `page` field in the view.

```rust
fn footer(&self, rows: &[Payment], cx: &mut Context<Self>) -> Div {
    let text_sm = cx.theme().text_sm;
    let muted_foreground = cx.theme().muted_foreground;
    let filtered = rows.len();
    let selected = rows
        .iter()
        .filter(|payment| self.selected.contains(payment.id))
        .count();
    markup! {
        <div flex items_center justify_end gap_2 py_4>
            <div flex_1 text_size={text_sm} text_color={muted_foreground}>
                {format!("{selected} of {filtered} row(s) selected.")}
            </div>
            <div flex gap_2>
                <Button
                    variant={ButtonVariant::Outline}
                    size={ButtonSize::Small}
                    disabled={self.page == 0}
                    on_click={cx.listener(|this, _, _, cx| {
                        this.page -= 1;
                        cx.notify();
                    })}
                >
                    "Previous"
                </Button>
                <Button
                    variant={ButtonVariant::Outline}
                    size={ButtonSize::Small}
                    disabled={(self.page + 1) * PAGE_SIZE >= filtered}
                    on_click={cx.listener(|this, _, _, cx| {
                        this.page += 1;
                        cx.notify();
                    })}
                >
                    "Next"
                </Button>
            </div>
        </div>
    }
}
```

## Sorting

Let's make the email column sortable.

```rust
#[derive(Clone, Copy, PartialEq)]
enum SortOrder {
    Ascending,
    Descending,
}

fn rows(&self, cx: &App) -> Vec<Payment> {
    let text = self.filter.read(cx).text().to_lowercase();
    let mut rows: Vec<Payment> = PAYMENTS
        .into_iter()
        .filter(|payment| payment.email.to_lowercase().contains(&text))
        .collect();
    if let Some(order) = self.sorting {
        rows.sort_by(|a, b| {
            let ordering = a.email.to_lowercase().cmp(&b.email.to_lowercase());
            match order {
                SortOrder::Ascending => ordering,
                SortOrder::Descending => ordering.reverse(),
            }
        });
    }
    rows
}

fn toggle_sorting(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
    self.sorting = match self.sorting {
        Some(SortOrder::Ascending) => Some(SortOrder::Descending),
        _ => Some(SortOrder::Ascending),
    };
    self.page = 0;
    cx.notify();
}

if self.visible[EMAIL] {
    <TableHead min_w={px(224.)}>
        <Button
            variant={ButtonVariant::Ghost}
            icon_end={IconName::ArrowUpDown}
            on_click={cx.listener(Self::toggle_sorting)}
        >
            "Email"
        </Button>
    </TableHead>
}
```

This will automatically sort the table (asc and desc) when the user toggles on the header cell.

## Filtering

Let's add a search input to filter emails in our table.

```rust
pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
    let filter = cx.new(InputState::new);
    let filter_changes = cx.subscribe(&filter, |this, _, _: &InputEvent, cx| {
        this.page = 0;
        cx.notify();
    });
    Self {
        filter,
        sorting: None,
        page: 0,
        selected: HashSet::new(),
        visible: [true; 3],
        columns_open: false,
        open_menu: None,
        _filter_changes: filter_changes,
    }
}

fn toolbar(&self, cx: &mut Context<Self>) -> Div {
    markup! {
        <div flex items_center py_4>
            <Input state={&self.filter} placeholder="Filter emails..." max_w={px(384.)} />
            <div ml_auto>{self.columns_menu(cx)}</div>
        </div>
    }
}
```

Filtering is now enabled for the `email` column. You can add filters to other columns as well.

## Visibility

Adding column visibility is fairly simple with a `DropdownMenu` of `DropdownMenuCheckboxItem`s.

```rust
fn columns_menu(&self, cx: &mut Context<Self>) -> DropdownMenu {
    let view = cx.entity();
    markup! {
        <DropdownMenu
            open={self.columns_open}
            on_open_change={Self::update(&view, |this, open| this.columns_open = open)}
            trigger=<Button
                variant={ButtonVariant::Outline}
                icon_end={IconName::ChevronDown}
                expanded={self.columns_open}
            >
                "Columns"
            </Button>
        >
            <DropdownMenuContent align={DropdownMenuAlign::End} w={px(176.)}>
                <DropdownMenuGroup>
                    for (ix, name) in COLUMNS.into_iter().enumerate() {
                        <DropdownMenuCheckboxItem
                            id={("column", ix)}
                            checked={self.visible[ix]}
                            on_change={Self::update(&view, move |this, checked| this.visible[ix] = checked)}
                        >
                            {name}
                        </DropdownMenuCheckboxItem>
                    }
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
```

This adds a dropdown menu that you can use to toggle column visibility.

## Row Selection

Next, we're going to add row selection to our table.

```rust
fn header(&self, page: &[Payment], cx: &mut Context<Self>) -> TableHeader {
    let view = cx.entity();
    let ids: Vec<&'static str> = page.iter().map(|payment| payment.id).collect();
    let all = !ids.is_empty() && ids.iter().all(|id| self.selected.contains(id));
    let some = ids.iter().any(|id| self.selected.contains(id));
    markup! {
        <TableHeader>
            <TableRow>
                <TableHead w={px(24.)}>
                    <Checkbox
                        id="select-all"
                        checked={all}
                        indeterminate={some && !all}
                        on_change={Self::update(&view, move |this, checked| this.select(&ids, checked))}
                    />
                </TableHead>
                if self.visible[STATUS] {
                    <TableHead>"Status"</TableHead>
                }
                if self.visible[EMAIL] {
                    <TableHead min_w={px(224.)}>
                        <Button
                            variant={ButtonVariant::Ghost}
                            icon_end={IconName::ArrowUpDown}
                            on_click={cx.listener(Self::toggle_sorting)}
                        >
                            "Email"
                        </Button>
                    </TableHead>
                }
                if self.visible[AMOUNT] {
                    <TableHead justify_end>"Amount"</TableHead>
                }
                <TableHead w={px(40.)} />
            </TableRow>
        </TableHeader>
    }
}

<TableCell w={px(24.)}>
    <Checkbox
        id={("select", ix)}
        checked={selected}
        on_change={Self::update(&view, move |this, checked| this.select(&[id], checked))}
    />
</TableCell>

fn select(&mut self, ids: &[&'static str], checked: bool) {
    for id in ids {
        if checked {
            self.selected.insert(id);
        } else {
            self.selected.remove(id);
        }
    }
}
```

This adds a checkbox to each row and a checkbox in the header to select all rows.

You can show the number of selected rows below the table.

```rust
<div flex_1 text_size={text_sm} text_color={muted_foreground}>
    {format!("{selected} of {filtered} row(s) selected.")}
</div>
```
