use gpui::{App, FontWeight, IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const COMPONENTS: [(&str, &str); 6] = [
    (
        "Alert Dialog",
        "A modal dialog that interrupts the user with important content and expects a response.",
    ),
    (
        "Hover Card",
        "For sighted users to preview content available behind a link.",
    ),
    (
        "Progress",
        "Displays an indicator showing the completion progress of a task, typically displayed as a progress bar.",
    ),
    ("Scroll-area", "Visually or semantically separates content."),
    (
        "Tabs",
        "A set of layered sections of content—known as tab panels—that are displayed one at a time.",
    ),
    (
        "Tooltip",
        "A popup that displays information related to an element when the element receives keyboard focus or the mouse hovers over it.",
    ),
];

pub fn navigation_menu_demo(cx: &App) -> impl IntoElement {
    markup! {
        <NavigationMenu>
            <NavigationMenuItem trigger="Getting started">
                <div flex flex_col w={px(384.)}>
                    {list_item(("getting-started", 0), "Introduction", "Re-usable components built with Tailwind CSS.", cx)}
                    {list_item(("getting-started", 1), "Installation", "How to install dependencies and structure your app.", cx)}
                    {list_item(("getting-started", 2), "Typography", "Styles for headings, paragraphs, lists...etc", cx)}
                </div>
            </NavigationMenuItem>
            <NavigationMenuItem trigger="Components">
                <div grid grid_cols={2} items_start gap_2 w={px(600.)}>
                    {..COMPONENTS.iter().enumerate().map(|(ix, (title, description))| {
                        list_item(("component", ix), title, description, cx)
                    })}
                </div>
            </NavigationMenuItem>
            <NavigationMenuItem trigger="With Icon">
                <div flex flex_col w={px(200.)}>
                    <NavigationMenuLink>
                        {Icon::new(IconName::CircleAlert)}
                        "Backlog"
                    </NavigationMenuLink>
                    <NavigationMenuLink>
                        {Icon::new(IconName::CircleDashed)}
                        "To Do"
                    </NavigationMenuLink>
                    <NavigationMenuLink>
                        {Icon::new(IconName::CircleCheck)}
                        "Done"
                    </NavigationMenuLink>
                </div>
            </NavigationMenuItem>
            <NavigationMenuItem>
                <NavigationMenuLink trigger_style=true>"Docs"</NavigationMenuLink>
            </NavigationMenuItem>
        </NavigationMenu>
    }
}

fn list_item(
    id: (&'static str, usize),
    title: &'static str,
    description: &'static str,
    cx: &App,
) -> NavigationMenuLink {
    markup! {
        <NavigationMenuLink id={id}>
            <div flex flex_col gap_1 text_size={cx.theme().text_sm} flex_1 min_w_0>
                <div line_height={px(14.)} font_weight={FontWeight::MEDIUM}>{title}</div>
                <div line_clamp={2} text_ellipsis text_color={cx.theme().muted_foreground}>{description}</div>
            </div>
        </NavigationMenuLink>
    }
}
