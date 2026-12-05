//! The header row and the document rows of the table.

use std::time::Duration;

use gpui::{
    AnyElement, App, Context, Div, Entity, Focusable, Hsla, IntoElement, Window, div, prelude::*, px, rgb,
    transparent_black,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use super::{
    DataTable, FORM_CONTEXT, SubmitCell,
    columns::{ACTIONS_SHARE, Column, DRAG_WIDTH, HEADER_SHARE, SELECT_SHARE, basis},
    data::{DOCUMENTS, UNASSIGNED},
    paging::PageSelection,
};

/// The reviewers an unassigned document can get.
const REVIEWERS: [&str; 2] = ["Eddie Lake", "Jamik Tashpulatov"];

impl DataTable {
    pub(super) fn header(&self, cx: &mut Context<Self>) -> TableHeader {
        let view = cx.entity();
        let theme = cx.theme();
        let ids: Vec<usize> = self.page_range().map(|ix| DOCUMENTS[ix].id).collect();
        let selection = PageSelection::of(&ids, &self.selected);
        markup! {
            <TableHeader bg={theme.muted} rounded_t={theme.radius_lg - px(1.)}>
                <TableRow>
                    <TableHead w={DRAG_WIDTH} />
                    <TableHead col_span={SELECT_SHARE} flex_basis={basis(SELECT_SHARE)} justify_center>
                        <Checkbox
                            id="select-page"
                            checked={selection.all}
                            indeterminate={selection.indeterminate()}
                            on_change={Self::update(&view, move |this, checked| this.select(&ids, checked))}
                        />
                    </TableHead>
                    <TableHead col_span={HEADER_SHARE} flex_basis={basis(HEADER_SHARE)}>"Header"</TableHead>
                    for column in self.visible_columns() {
                        <TableHead col_span={column.share()} flex_basis={basis(column.share())} when={column.right_aligned(), |head| head.justify_end()}>
                            {column.title()}
                        </TableHead>
                    }
                    <TableHead col_span={ACTIONS_SHARE} flex_basis={basis(ACTIONS_SHARE)} />
                </TableRow>
            </TableHeader>
        }
    }

    pub(super) fn body(&self, window: &Window, cx: &mut Context<Self>) -> TableBody {
        let rows: Vec<TableRow> = self.page_range().map(|ix| self.row(ix, window, cx)).collect();
        TableBody::new().children(rows)
    }

    fn row(&self, ix: usize, window: &Window, cx: &mut Context<Self>) -> TableRow {
        let view = cx.entity();
        let document = &DOCUMENTS[ix];
        let id = document.id;
        let selected = self.selected.contains(&id);
        let cells: Vec<TableCell> = self
            .visible_columns()
            .into_iter()
            .map(|column| TableCell::new().col_span(column.share()).flex_basis(basis(column.share())).child(self.cell(column, ix, window, cx)))
            .collect();
        markup! {
            <TableRow id={("document", ix)} {selected}>
                <TableCell w={DRAG_WIDTH}>{drag_handle(cx)}</TableCell>
                <TableCell col_span={SELECT_SHARE} flex_basis={basis(SELECT_SHARE)} justify_center>
                    <Checkbox
                        id={("select", ix)}
                        checked={selected}
                        on_change={Self::update(&view, move |this, checked| this.select(&[id], checked))}
                    />
                </TableCell>
                <TableCell col_span={HEADER_SHARE} flex_basis={basis(HEADER_SHARE)}>
                    <Button
                        id={("open", ix)}
                        variant={ButtonVariant::Link}
                        px_0
                        text_color={cx.theme().foreground}
                        on_click={cx.listener(move |this, _, _, cx| this.open_viewer(ix, cx))}
                    >
                        {document.header}
                    </Button>
                </TableCell>
                {..cells}
                <TableCell col_span={ACTIONS_SHARE} flex_basis={basis(ACTIONS_SHARE)}>{self.actions(ix, cx)}</TableCell>
            </TableRow>
        }
    }

    fn cell(&self, column: Column, ix: usize, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let document = &DOCUMENTS[ix];
        match column {
            Column::Type => div().flex().w_32().child(outline_badge(cx).child(document.kind)).into_any_element(),
            Column::Status => outline_badge(cx)
                .child(status_icon(document.status == "Done", cx))
                .child(document.status)
                .into_any_element(),
            Column::Target => inline_input(&self.targets[ix], ("target", ix), document.header, window, cx),
            Column::Limit => inline_input(&self.limits[ix], ("limit", ix), document.header, window, cx),
            Column::Reviewer if document.reviewer == UNASSIGNED => self.reviewer_select(ix, cx).into_any_element(),
            Column::Reviewer => document.reviewer.into_any_element(),
        }
    }

    fn reviewer_select(&self, ix: usize, cx: &mut Context<Self>) -> Select {
        let view = cx.entity();
        markup! {
            <Select
                id={("reviewer", ix)}
                value={self.reviewers[ix].clone()}
                on_change={Self::update(&view, move |this, value| this.reviewers[ix] = value)}
                trigger=<SelectTrigger size={SelectSize::Small} w={px(152.)} placeholder={UNASSIGNED} />
            >
                <SelectContent>
                    <SelectGroup>
                        for reviewer in REVIEWERS {
                            <SelectItem value={reviewer}>{reviewer}</SelectItem>
                        }
                    </SelectGroup>
                </SelectContent>
            </Select>
        }
    }

    fn actions(&self, ix: usize, cx: &mut Context<Self>) -> DropdownMenu {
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
                    size={ButtonSize::Icon}
                    text_color={cx.theme().muted_foreground}
                    expanded={open}
                >
                    {Icon::new(IconName::EllipsisVertical)}
                </Button>
            >
                <DropdownMenuContent align={DropdownMenuAlign::End} w={px(128.)}>
                    <DropdownMenuGroup>
                        <DropdownMenuItem>"Edit"</DropdownMenuItem>
                        <DropdownMenuItem>"Make a copy"</DropdownMenuItem>
                        <DropdownMenuItem>"Favorite"</DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuGroup>
                        <DropdownMenuItem variant={DropdownMenuItemVariant::Destructive}>"Delete"</DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        }
    }
}

/// The grip of a row. Rows cannot be dragged yet, so it is only drawn.
fn drag_handle(cx: &App) -> Div {
    markup! {
        <div size_7 flex items_center justify_center text_color={cx.theme().muted_foreground}>
            {Icon::new(IconName::GripVertical).size_3()}
        </div>
    }
}

fn outline_badge(cx: &App) -> Badge {
    Badge::new()
        .variant(BadgeVariant::Outline)
        .px_1p5()
        .text_color(cx.theme().muted_foreground)
}

/// A green check circle for a done section, a loader for the others.
fn status_icon(done: bool, cx: &App) -> AnyElement {
    if !done {
        return Icon::new(IconName::Loader).size_3().into_any_element();
    }
    markup! {
        <div relative flex_none size_3>
            {Icon::new(IconName::CircleCheck).filled(true).size_3().text_color(done_fill(cx))}
            {Icon::new(IconName::CircleCheck).absolute().top_0().left_0().size_3()}
        </div>
    }
    .into_any_element()
}

/// `fill-green-500 dark:fill-green-400`: Tailwind greens, which the theme has no token for.
fn done_fill(cx: &App) -> Hsla {
    match cx.theme().mode() {
        ThemeMode::Dark => rgb(0x05df72).into(),
        ThemeMode::Light => rgb(0x00c950).into(),
    }
}

/// A borderless number input that shows its border while focused. Enter saves it, like the
/// form around each shadcn cell.
fn inline_input(
    state: &Entity<InputState>,
    id: (&'static str, usize),
    header: &'static str,
    window: &Window,
    cx: &App,
) -> AnyElement {
    let focused = state.read(cx).focus_handle(cx).is_focused(window);
    markup! {
        <div key_context={FORM_CONTEXT} on_action={move |_: &SubmitCell, _, cx| save(header, cx)}>
            <Input
                id={id}
                state={state}
                w_16
                text_right
                when={!focused, |input| input.border_color(transparent_black()).bg(transparent_black())}
            />
        </div>
    }
    .into_any_element()
}

/// Saves a cell: a loading toast for a second, then "Done".
fn save(header: &'static str, cx: &mut App) {
    let task = cx.spawn(async move |cx| {
        cx.background_executor().timer(Duration::from_secs(1)).await;
        Ok::<_, ()>(())
    });
    Toaster::promise(
        task,
        format!("Saving {header}"),
        |_| "Done".into(),
        |_| "Error".into(),
        cx,
    );
}
