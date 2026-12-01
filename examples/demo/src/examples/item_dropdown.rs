use gpui::{Context, IntoElement, Render, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

struct Person {
    username: &'static str,
    avatar: &'static str,
    email: &'static str,
}

const PEOPLE: [Person; 3] = [
    Person {
        username: "shadcn",
        avatar: "images/shadcn.jpg",
        email: "shadcn@vercel.com",
    },
    Person {
        username: "maxleiter",
        avatar: "images/maxleiter.png",
        email: "maxleiter@vercel.com",
    },
    Person {
        username: "evilrabbit",
        avatar: "images/evilrabbit.png",
        email: "evilrabbit@vercel.com",
    },
];

pub struct ItemDropdown {
    open: bool,
}

impl ItemDropdown {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for ItemDropdown {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <DropdownMenu
                open={self.open}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.open = open;
                    cx.notify();
                })}
                trigger=<Button
                    variant={ButtonVariant::Outline}
                    icon_end={IconName::ChevronDown}
                    expanded={self.open}
                >
                    "Select"
                </Button>
            >
                <DropdownMenuContent w={px(192.)} align={DropdownMenuAlign::End}>
                    <DropdownMenuGroup>
                        for (ix, person) in PEOPLE.iter().enumerate() {
                            <DropdownMenuItem id={("item_dropdown", ix)}>
                                <Item size={ItemSize::ExtraSmall} w_full p_0>
                                    <ItemMedia>
                                        <Avatar
                                            image={person.avatar}
                                            fallback={&person.username[..1]}
                                            grayscale=true
                                            w={px(26.)}
                                            h={px(26.)}
                                        />
                                    </ItemMedia>
                                    <ItemContent gap_0>
                                        <ItemTitle>{person.username}</ItemTitle>
                                        <ItemDescription line_height={px(12.)}>{person.email}</ItemDescription>
                                    </ItemContent>
                                </Item>
                            </DropdownMenuItem>
                        }
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        }
    }
}
