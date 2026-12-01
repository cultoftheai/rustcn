//! shadcn `<Message>` and `<MessageGroup>`: one row of a conversation, with an optional
//! avatar, header and footer around the message surface, and a column of consecutive rows.

use gpui::{
    AlignSelf, AnyElement, App, Div, FontWeight, StyleRefinement, Window, div, prelude::*, px,
};

use crate::theme::{ActiveTheme, Theme};

/// Side of the conversation a [`Message`] sits on.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageAlign {
    #[default]
    Start,
    End,
}

/// One message row of a conversation: an optional avatar, and a column with an optional
/// header, the children (the message surface, usually a `Bubble`) and an optional footer.
#[derive(IntoElement, Default)]
pub struct Message {
    align: MessageAlign,
    avatar: Option<AnyElement>,
    header: Option<AnyElement>,
    footer: Option<AnyElement>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A column of consecutive messages from the same sender, 8px apart.
#[derive(IntoElement, Default)]
pub struct MessageGroup {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(Message, MessageGroup);
impl_parent_element!(Message, MessageGroup);

impl Message {
    /// Creates an empty message at the start of the conversation.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the side of the conversation. `End` puts the avatar at the end of the row
    /// and the header, children and footer at the end of the column.
    pub fn align(mut self, align: MessageAlign) -> Self {
        self.align = align;
        self
    }

    /// Sets the avatar slot, at the bottom of the row. Pass an empty `div()` to keep
    /// the 32px of an avatar free on the earlier messages of a group.
    pub fn avatar(mut self, avatar: impl IntoElement) -> Self {
        self.avatar = Some(avatar.into_any_element());
        self
    }

    /// Sets the header slot, above the children: a sender name.
    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    /// Sets the footer slot, below the children: a status or actions.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }
}

impl MessageGroup {
    /// Creates an empty group.
    pub fn new() -> Self {
        Self::default()
    }
}

impl RenderOnce for MessageGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut root = div().flex().flex_col().min_w_0().gap_2();
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

impl RenderOnce for Message {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let has_footer = self.footer.is_some();
        let mut root = row(self.align, theme);
        root.style().refine(&self.style);
        root.when_some(self.avatar, |root, avatar| {
            root.child(avatar_slot(avatar, has_footer, theme))
        })
        .child(content_column(
            self.align,
            self.header,
            self.children,
            self.footer,
            theme,
        ))
    }
}

/// The row of a message: 14px text, 8px between the avatar and the content, reversed for
/// `End`.
fn row(align: MessageAlign, theme: &Theme) -> Div {
    div()
        .relative()
        .flex()
        .w_full()
        .min_w_0()
        .gap_2()
        .text_size(theme.text_sm)
        .line_height(px(20.))
        .when(align == MessageAlign::End, |row| row.flex_row_reverse())
}

/// The round, muted box of the avatar at the bottom of the row, at least 32px wide. It moves
/// 32px up when the message has a footer, so it lines up with the message surface.
fn avatar_slot(avatar: AnyElement, has_footer: bool, theme: &Theme) -> Div {
    let mut slot = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .rounded_full()
        .bg(theme.muted)
        .min_w(px(32.))
        .when(has_footer, |slot| slot.relative().top(px(-32.)));
    slot.style().align_self = Some(AlignSelf::FlexEnd);
    slot.child(avatar)
}

/// The column of the header, the children and the footer, 10px apart. In an `End` message
/// every part sits at the end of the column, at its own width.
fn content_column(
    align: MessageAlign,
    header: Option<AnyElement>,
    children: Vec<AnyElement>,
    footer: Option<AnyElement>,
    theme: &Theme,
) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap_2p5()
        .when(align == MessageAlign::End, |column| column.items_end())
        .when_some(header, |column, header| {
            column.child(caption(theme).child(header))
        })
        .children(children)
        .when_some(footer, |column, footer| {
            column.child(footer_slot(align, theme).child(footer))
        })
}

/// The footer box: a caption whose content is pushed to the end in an `End` message.
fn footer_slot(align: MessageAlign, theme: &Theme) -> Div {
    caption(theme).when(align == MessageAlign::End, |footer| footer.justify_end())
}

/// The box of the header and the footer: muted 12px medium text, 12px from the sides.
fn caption(theme: &Theme) -> Div {
    div()
        .flex()
        .max_w_full()
        .min_w_0()
        .items_center()
        .px_3()
        .text_size(theme.text_xs)
        .line_height(px(16.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme.muted_foreground)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let message = Message::new();
        assert_eq!(message.align, MessageAlign::Start);
        assert!(message.avatar.is_none());
        assert!(message.header.is_none());
        assert!(message.footer.is_none());
        assert!(message.children.is_empty());
        assert!(MessageGroup::new().children.is_empty());
    }

    #[test]
    fn setters_store_values() {
        let message = Message::new()
            .align(MessageAlign::End)
            .avatar(div())
            .header("Olivia")
            .footer("Delivered")
            .child("Hello");
        assert_eq!(message.align, MessageAlign::End);
        assert!(message.avatar.is_some());
        assert!(message.header.is_some());
        assert!(message.footer.is_some());
        assert_eq!(message.children.len(), 1);
        let group = MessageGroup::new()
            .child(Message::new())
            .child(Message::new());
        assert_eq!(group.children.len(), 2);
    }
}
