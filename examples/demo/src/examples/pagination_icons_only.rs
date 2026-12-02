use gpui::{Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct PaginationIconsOnly {
    rows_per_page: Option<SharedString>,
}

impl PaginationIconsOnly {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            rows_per_page: Some("25".into()),
        }
    }
}

impl Render for PaginationIconsOnly {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <div flex items_center justify_between gap_4>
                <div flex items_center gap_2>
                    <Label>"Rows per page"</Label>
                    <Select
                        value={self.rows_per_page.clone()}
                        on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                            this.rows_per_page = value;
                            cx.notify();
                        })}
                        trigger=<SelectTrigger w={px(80.)} />
                    >
                        <SelectContent>
                            <SelectGroup>
                                <SelectItem value="10">"10"</SelectItem>
                                <SelectItem value="25">"25"</SelectItem>
                                <SelectItem value="50">"50"</SelectItem>
                                <SelectItem value="100">"100"</SelectItem>
                            </SelectGroup>
                        </SelectContent>
                    </Select>
                </div>
                <Pagination mx_0 w_auto>
                    <PaginationContent>
                        <PaginationItem>
                            <PaginationPrevious />
                        </PaginationItem>
                        <PaginationItem>
                            <PaginationNext />
                        </PaginationItem>
                    </PaginationContent>
                </Pagination>
            </div>
        }
    }
}
