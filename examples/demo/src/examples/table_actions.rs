use gpui::{Context, FontWeight, IntoElement, Render, Window, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const PRODUCTS: [(&str, &str); 3] = [
    ("Wireless Mouse", "$29.99"),
    ("Mechanical Keyboard", "$129.99"),
    ("USB-C Hub", "$49.99"),
];

pub struct TableActions {
    open: Option<usize>,
}

impl TableActions {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: None }
    }
}

impl Render for TableActions {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHead>"Product"</TableHead>
                        <TableHead>"Price"</TableHead>
                        <TableHead justify_end>"Actions"</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    for (ix, (product, price)) in PRODUCTS.into_iter().enumerate() {
                        <TableRow id={("product", ix)} expanded={self.open == Some(ix)}>
                            <TableCell font_weight={FontWeight::MEDIUM}>{product}</TableCell>
                            <TableCell>{price}</TableCell>
                            <TableCell justify_end>
                                <DropdownMenu
                                    id={("actions", ix)}
                                    open={self.open == Some(ix)}
                                    on_open_change={{
                                        let view = view.clone();
                                        move |open, _, cx| view.update(cx, |this, cx| {
                                            if open {
                                                this.open = Some(ix);
                                            } else if this.open == Some(ix) {
                                                this.open = None;
                                            }
                                            cx.notify();
                                        })
                                    }}
                                    trigger=<Button
                                        id={("actions-trigger", ix)}
                                        variant={ButtonVariant::Ghost}
                                        size={ButtonSize::Icon}
                                        expanded={self.open == Some(ix)}
                                    >
                                        {Icon::new(IconName::Ellipsis)}
                                    </Button>
                                >
                                    <DropdownMenuContent align={DropdownMenuAlign::End}>
                                        <DropdownMenuItem>"Edit"</DropdownMenuItem>
                                        <DropdownMenuItem>"Duplicate"</DropdownMenuItem>
                                        <DropdownMenuSeparator />
                                        <DropdownMenuItem variant={DropdownMenuItemVariant::Destructive}>
                                            "Delete"
                                        </DropdownMenuItem>
                                    </DropdownMenuContent>
                                </DropdownMenu>
                            </TableCell>
                        </TableRow>
                    }
                </TableBody>
            </Table>
        }
    }
}
