use gpui::{Context, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct InputGroupDropdown {
    more_open: bool,
    search_open: bool,
}

impl InputGroupDropdown {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            more_open: false,
            search_open: false,
        }
    }
}

impl Render for InputGroupDropdown {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (more_view, search_view) = (cx.entity(), cx.entity());
        markup! {
            <div flex flex_col gap_4 w_full max_w={px(384.)}>
                <InputGroup>
                    <InputGroupInput placeholder="Enter file name" />
                    <InputGroupAddon align={InputGroupAddonAlign::InlineEnd}>
                        <DropdownMenu
                            open={self.more_open}
                            on_open_change={move |open, _, cx| more_view.update(cx, |this, cx| {
                                this.more_open = open;
                                cx.notify();
                            })}
                            trigger=<InputGroupButton
                                size={InputGroupButtonSize::IconExtraSmall}
                                expanded={self.more_open}
                            >
                                {Icon::new(IconName::Ellipsis)}
                            </InputGroupButton>
                        >
                            <DropdownMenuContent
                                align={DropdownMenuAlign::End}
                                side_offset={px(8.)}
                                align_offset={px(-4.)}
                            >
                                <DropdownMenuGroup>
                                    <DropdownMenuItem>"Settings"</DropdownMenuItem>
                                    <DropdownMenuItem>"Copy path"</DropdownMenuItem>
                                    <DropdownMenuItem>"Open location"</DropdownMenuItem>
                                </DropdownMenuGroup>
                            </DropdownMenuContent>
                        </DropdownMenu>
                    </InputGroupAddon>
                </InputGroup>
                <InputGroup>
                    <InputGroupInput placeholder="Enter search query" />
                    <InputGroupAddon align={InputGroupAddonAlign::InlineEnd}>
                        <DropdownMenu
                            open={self.search_open}
                            on_open_change={move |open, _, cx| search_view.update(cx, |this, cx| {
                                this.search_open = open;
                                cx.notify();
                            })}
                            trigger=<InputGroupButton
                                expanded={self.search_open}
                                pr_1p5
                                text_size={cx.theme().text_xs}
                            >
                                "Search In..."
                                {Icon::new(IconName::ChevronDown).size(px(12.))}
                            </InputGroupButton>
                        >
                            <DropdownMenuContent
                                align={DropdownMenuAlign::End}
                                side_offset={px(8.)}
                                align_offset={px(-4.)}
                            >
                                <DropdownMenuGroup>
                                    <DropdownMenuItem>"Documentation"</DropdownMenuItem>
                                    <DropdownMenuItem>"Blog Posts"</DropdownMenuItem>
                                    <DropdownMenuItem>"Changelog"</DropdownMenuItem>
                                </DropdownMenuGroup>
                            </DropdownMenuContent>
                        </DropdownMenu>
                    </InputGroupAddon>
                </InputGroup>
            </div>
        }
    }
}
