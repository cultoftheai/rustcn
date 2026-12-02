use gpui::{Context, IntoElement, Render, Window, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct BreadcrumbDemo {
    open: bool,
}

impl BreadcrumbDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for BreadcrumbDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <Breadcrumb>
                <BreadcrumbItem>
                    <BreadcrumbLink>"Home"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <DropdownMenu
                        open={self.open}
                        on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                            this.open = open;
                            cx.notify();
                        })}
                        trigger=<Button
                            size={ButtonSize::IconSmall}
                            variant={ButtonVariant::Ghost}
                            expanded={self.open}
                        >
                            <BreadcrumbEllipsis />
                        </Button>
                    >
                        <DropdownMenuContent align={DropdownMenuAlign::Start}>
                            <DropdownMenuGroup>
                                <DropdownMenuItem>"Documentation"</DropdownMenuItem>
                                <DropdownMenuItem>"Themes"</DropdownMenuItem>
                                <DropdownMenuItem>"GitHub"</DropdownMenuItem>
                            </DropdownMenuGroup>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbLink>"Components"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbPage>"Breadcrumb"</BreadcrumbPage>
                </BreadcrumbItem>
            </Breadcrumb>
        }
    }
}
