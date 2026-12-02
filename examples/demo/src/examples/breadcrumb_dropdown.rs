use gpui::{Context, IntoElement, Render, Window, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct BreadcrumbDropdown {
    open: bool,
}

impl BreadcrumbDropdown {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for BreadcrumbDropdown {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <Breadcrumb>
                <BreadcrumbItem>
                    <BreadcrumbLink>"Home"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator>
                    {Icon::new(IconName::Dot).size_3p5()}
                </BreadcrumbSeparator>
                <BreadcrumbItem>
                    <DropdownMenu
                        open={self.open}
                        on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                            this.open = open;
                            cx.notify();
                        })}
                        trigger=<div flex items_center gap_1>
                            "Components"
                            {Icon::new(IconName::ChevronDown).size_3p5()}
                        </div>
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
                <BreadcrumbSeparator>
                    {Icon::new(IconName::Dot).size_3p5()}
                </BreadcrumbSeparator>
                <BreadcrumbItem>
                    <BreadcrumbPage>"Breadcrumb"</BreadcrumbPage>
                </BreadcrumbItem>
            </Breadcrumb>
        }
    }
}
