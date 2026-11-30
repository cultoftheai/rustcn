//! shadcn `<Card>` and its compound parts.

use gpui::{
    AnyElement, App, Div, FontWeight, StyleRefinement, Window, div, prelude::*, px, relative,
};

use crate::theme::ActiveTheme;

macro_rules! card_part {
    ($(#[$doc:meta] $name:ident => $render:expr;)*) => {$(
        #[$doc]
        #[derive(IntoElement, Default)]
        pub struct $name {
            style: StyleRefinement,
            children: Vec<AnyElement>,
        }

        impl_styled!($name);
        impl_parent_element!($name);

        impl $name {
            /// Creates an empty part.
            pub fn new() -> Self {
                Self::default()
            }
        }

        impl RenderOnce for $name {
            fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
                let render: fn(&App) -> Div = $render;
                let mut root = render(cx);
                root.style().refine(&self.style);
                root.children(self.children)
            }
        }
    )*};
}

card_part! {
    /// A bordered surface grouping related content.
    Card => |cx| {
        let theme = cx.theme();
        div()
            .flex()
            .flex_col()
            .rounded(theme.radius_lg)
            .border_1()
            .border_color(theme.border)
            .bg(theme.card)
            .text_color(theme.card_foreground)
            .shadow_sm()
    };
    /// The top section of a [`Card`], usually holding a title and description.
    CardHeader => |_| div().flex().flex_col().gap(px(6.)).p_6();
    /// The heading of a [`Card`].
    CardTitle => |cx| {
        div()
            .text_size(cx.theme().text_2xl)
            .font_weight(FontWeight::SEMIBOLD)
            .line_height(relative(1.))
    };
    /// Secondary text below a [`CardTitle`].
    CardDescription => |cx| {
        let theme = cx.theme();
        div().text_size(theme.text_sm).text_color(theme.muted_foreground)
    };
    /// The main body of a [`Card`].
    CardContent => |_| div().p_6().pt_0();
    /// The bottom row of a [`Card`], usually holding actions.
    CardFooter => |_| div().flex().items_center().p_6().pt_0();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_collect_children() {
        let card = Card::new()
            .child(CardHeader::new().child(CardTitle::new().child("Title")))
            .child(CardContent::new())
            .child(CardFooter::new());
        assert_eq!(card.children.len(), 3);
        assert_eq!(CardDescription::new().child("text").children.len(), 1);
    }
}
