use std::collections::HashSet;

use gpui::{
    App, ClickEvent, ClipboardItem, Context, Div, Entity, FontWeight, IntoElement, Render,
    Subscription, Window, div, prelude::*, px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const PAGE_SIZE: usize = 10;
const COLUMNS: [&str; 3] = ["Status", "Email", "Amount"];
const STATUS: usize = 0;
const EMAIL: usize = 1;
const AMOUNT: usize = 2;

#[derive(Clone, Copy)]
enum PaymentStatus {
    Processing,
    Success,
    Failed,
}

impl PaymentStatus {
    fn label(self) -> &'static str {
        match self {
            Self::Processing => "Processing",
            Self::Success => "Success",
            Self::Failed => "Failed",
        }
    }
}

#[derive(Clone, Copy)]
struct Payment {
    id: &'static str,
    amount: f64,
    status: PaymentStatus,
    email: &'static str,
}

const PAYMENTS: [Payment; 5] = [
    Payment {
        id: "m5gr84i9",
        amount: 316.,
        status: PaymentStatus::Success,
        email: "ken99@example.com",
    },
    Payment {
        id: "3u1reuv4",
        amount: 242.,
        status: PaymentStatus::Success,
        email: "Abe45@example.com",
    },
    Payment {
        id: "derv1ws0",
        amount: 837.,
        status: PaymentStatus::Processing,
        email: "Monserrat44@example.com",
    },
    Payment {
        id: "5kma53ae",
        amount: 874.,
        status: PaymentStatus::Success,
        email: "Silas22@example.com",
    },
    Payment {
        id: "bhqecj4p",
        amount: 721.,
        status: PaymentStatus::Failed,
        email: "carmella@example.com",
    },
];

#[derive(Clone, Copy, PartialEq)]
enum SortOrder {
    Ascending,
    Descending,
}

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

    fn page_rows(&self, rows: &[Payment]) -> Vec<Payment> {
        rows.iter()
            .skip(self.page * PAGE_SIZE)
            .take(PAGE_SIZE)
            .copied()
            .collect()
    }

    fn select(&mut self, ids: &[&'static str], checked: bool) {
        for id in ids {
            if checked {
                self.selected.insert(id);
            } else {
                self.selected.remove(id);
            }
        }
    }

    fn toggle_sorting(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.sorting = match self.sorting {
            Some(SortOrder::Ascending) => Some(SortOrder::Descending),
            _ => Some(SortOrder::Ascending),
        };
        self.page = 0;
        cx.notify();
    }

    fn toolbar(&self, cx: &mut Context<Self>) -> Div {
        markup! {
            <div flex items_center py_4>
                <Input state={&self.filter} placeholder="Filter emails..." max_w={px(384.)} />
                <div ml_auto>{self.columns_menu(cx)}</div>
            </div>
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
                    {Icon::new(IconName::Ellipsis).size_3()}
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
}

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
