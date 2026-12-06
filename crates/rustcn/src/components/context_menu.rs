//! shadcn `<ContextMenu>`: a menu of actions that opens at the pointer on a right click.

use std::{panic::Location, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, Div, ElementId, Entity, MouseButton, Pixels, Point, Size,
    StyleRefinement, Window, div, prelude::*, px,
};

use super::dropdown_menu::{
    self, DropdownMenuAlign, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuEntry,
    DropdownMenuGroup, DropdownMenuItem, DropdownMenuItemVariant, DropdownMenuLabel,
    DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuSide,
    DropdownMenuSub, DropdownMenuSubTrigger, MenuState, OpenChangeHandler, PanelLayout,
};

/// The [`DropdownMenuSide`] enum under its context menu name.
pub type ContextMenuSide = DropdownMenuSide;
/// The [`DropdownMenuAlign`] enum under its context menu name.
pub type ContextMenuAlign = DropdownMenuAlign;
/// The [`DropdownMenuItemVariant`] enum under its context menu name.
pub type ContextMenuItemVariant = DropdownMenuItemVariant;
/// The [`DropdownMenuEntry`] type under its context menu name.
pub type ContextMenuEntry = DropdownMenuEntry;
/// The [`DropdownMenuGroup`] part under its context menu name.
pub type ContextMenuGroup = DropdownMenuGroup;
/// The [`DropdownMenuLabel`] part under its context menu name.
pub type ContextMenuLabel = DropdownMenuLabel;
/// The [`DropdownMenuItem`] part under its context menu name.
pub type ContextMenuItem = DropdownMenuItem;
/// The [`DropdownMenuCheckboxItem`] part under its context menu name.
pub type ContextMenuCheckboxItem = DropdownMenuCheckboxItem;
/// The [`DropdownMenuRadioGroup`] part under its context menu name.
pub type ContextMenuRadioGroup = DropdownMenuRadioGroup;
/// The [`DropdownMenuRadioItem`] part under its context menu name.
pub type ContextMenuRadioItem = DropdownMenuRadioItem;
/// The [`DropdownMenuSeparator`] part under its context menu name.
pub type ContextMenuSeparator = DropdownMenuSeparator;
/// The [`DropdownMenuSub`] part under its context menu name.
pub type ContextMenuSub = DropdownMenuSub;
/// The [`DropdownMenuSubTrigger`] part under its context menu name.
pub type ContextMenuSubTrigger = DropdownMenuSubTrigger;

/// A menu that opens at the pointer on a right click on its trigger. It is controlled: keep
/// `open` in your view and set it in `on_open_change`. While open it blocks the page; a click
/// outside, Escape or a selected item reports `false`. Its id defaults to the call site of
/// [`ContextMenu::new`].
#[derive(IntoElement)]
pub struct ContextMenu {
    id: ElementId,
    open: bool,
    on_open_change: Option<OpenChangeHandler>,
    trigger: Option<AnyElement>,
    content: Option<ContextMenuContent>,
}

/// The panel of a [`ContextMenu`]: its entries, and where it opens next to the pointer.
pub struct ContextMenuContent {
    side: ContextMenuSide,
    align: ContextMenuAlign,
    side_offset: Pixels,
    align_offset: Pixels,
    style: StyleRefinement,
    entries: Vec<ContextMenuEntry>,
}

impl_styled!(ContextMenuContent);

impl Default for ContextMenu {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl ContextMenu {
    /// Creates a closed menu identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            open: false,
            on_open_change: None,
            trigger: None,
            content: None,
        }
    }

    /// Overrides the element id, which keys the menu state.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Shows or hides the menu.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the handler called with `true` on a right click on the trigger and with `false`
    /// when the menu closes. Store the value and pass it to [`ContextMenu::open`].
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Sets the area that opens the menu on a right click.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    /// Sets the content. A menu has one content: a second call replaces the first.
    pub fn child(mut self, content: ContextMenuContent) -> Self {
        self.content = Some(content);
        self
    }
}

impl ContextMenuContent {
    /// Creates an empty panel that opens right of the pointer, 4px lower.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the side of the pointer the panel opens on.
    pub fn side(mut self, side: ContextMenuSide) -> Self {
        self.side = side;
        self
    }

    /// Sets which edge of the panel lines up with the pointer.
    pub fn align(mut self, align: ContextMenuAlign) -> Self {
        self.align = align;
        self
    }

    /// Sets the distance between the panel and the pointer.
    pub fn side_offset(mut self, offset: Pixels) -> Self {
        self.side_offset = offset;
        self
    }

    /// Moves the panel along its side.
    pub fn align_offset(mut self, offset: Pixels) -> Self {
        self.align_offset = offset;
        self
    }

    /// Adds an entry.
    pub fn child(mut self, entry: impl Into<ContextMenuEntry>) -> Self {
        self.entries.push(entry.into());
        self
    }

    /// Adds entries.
    pub fn children(
        mut self,
        entries: impl IntoIterator<Item = impl Into<ContextMenuEntry>>,
    ) -> Self {
        self.entries.extend(entries.into_iter().map(Into::into));
        self
    }

    /// The same content as a [`DropdownMenuContent`], with the user style.
    fn into_dropdown(self) -> DropdownMenuContent {
        let mut menu = DropdownMenuContent::new()
            .side(self.side)
            .align(self.align)
            .side_offset(self.side_offset)
            .align_offset(self.align_offset)
            .children(self.entries);
        menu.style().refine(&self.style);
        menu
    }
}

impl Default for ContextMenuContent {
    fn default() -> Self {
        Self {
            side: ContextMenuSide::Right,
            align: ContextMenuAlign::Start,
            side_offset: px(0.),
            align_offset: px(4.),
            style: StyleRefinement::default(),
            entries: Vec::new(),
        }
    }
}

impl RenderOnce for ContextMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = dropdown_menu::use_menu_state(&self.id, self.open, window, cx);
        let panels = self.content.filter(|_| self.open).map(|content| {
            let anchor = anchor(state.read(cx).pointer, state.read(cx).trigger_bounds.get());
            let on_open_change = self.on_open_change.clone();
            let content = content.into_dropdown();
            let layout = panel_layout(anchor);
            dropdown_menu::overlay(
                &self.id,
                &state,
                on_open_change,
                content,
                layout,
                window,
                cx,
            )
        });
        trigger(self.trigger, &state, self.on_open_change, cx).children(panels)
    }
}

/// The wrapper of the trigger area. A right mouse down stores the pointer and reports `true`;
/// it also stores the trigger bounds.
fn trigger(
    trigger: Option<AnyElement>,
    state: &Entity<MenuState>,
    on_open_change: Option<OpenChangeHandler>,
    cx: &App,
) -> Div {
    let bounds = state.read(cx).trigger_bounds.clone();
    let state = state.clone();
    div()
        .flex()
        .on_children_prepainted(move |children, _, _| bounds.set(children.first().copied()))
        .on_mouse_down(MouseButton::Right, move |event, window, cx| {
            state.update(cx, |state, _| state.pointer = Some(event.position));
            if let Some(handler) = &on_open_change {
                handler(true, window, cx);
            }
        })
        .children(trigger)
}

/// 144px root minimum without anchor width, 144px sub minimum, 4px sub offset.
fn panel_layout(anchor: Option<Bounds<Pixels>>) -> PanelLayout {
    PanelLayout {
        anchor,
        match_anchor_width: false,
        root_min_width: px(144.),
        sub_min_width: px(144.),
        sub_align_offset: px(4.),
        check_at_start: false,
        label_text_sm: false,
        reopen_on_right_click: true,
    }
}

/// A 0x0 box at the right-click point, else at the top-left corner of the trigger.
fn anchor(
    pointer: Option<Point<Pixels>>,
    trigger: Option<Bounds<Pixels>>,
) -> Option<Bounds<Pixels>> {
    let origin = pointer.or(trigger.map(|trigger| trigger.origin))?;
    Some(Bounds::new(origin, Size::default()))
}

#[cfg(test)]
mod tests {
    use gpui::{point, size};

    use super::*;

    #[test]
    fn setters_store_values() {
        let menu = ContextMenu::new()
            .id("menu")
            .open(true)
            .on_open_change(|_, _, _| {})
            .trigger("Right click here")
            .child(ContextMenuContent::new());
        assert_eq!(menu.id, ElementId::Name("menu".into()));
        assert!(menu.open);
        assert!(menu.on_open_change.is_some());
        assert!(menu.trigger.is_some());
        assert!(menu.content.is_some());

        let content = ContextMenuContent::new()
            .side(ContextMenuSide::Top)
            .align(ContextMenuAlign::End)
            .side_offset(px(8.))
            .align_offset(px(2.))
            .child(ContextMenuSeparator::new())
            .children([ContextMenuItem::new(), ContextMenuItem::new()]);
        assert_eq!(content.side, ContextMenuSide::Top);
        assert_eq!(content.align, ContextMenuAlign::End);
        assert_eq!(
            (content.side_offset, content.align_offset),
            (px(8.), px(2.))
        );
        assert_eq!(content.entries.len(), 3);
    }

    #[test]
    fn defaults_are_closed_and_open_right_at_the_start() {
        assert!(!ContextMenu::new().open);
        let content = ContextMenuContent::new();
        assert_eq!(content.side, ContextMenuSide::Right);
        assert_eq!(content.align, ContextMenuAlign::Start);
        assert_eq!(
            (content.side_offset, content.align_offset),
            (px(0.), px(4.))
        );
    }

    #[test]
    fn panel_layout_follows_the_context_menu() {
        let anchor = Bounds::new(point(px(10.), px(20.)), Size::default());
        assert_eq!(
            panel_layout(Some(anchor)),
            PanelLayout {
                anchor: Some(anchor),
                match_anchor_width: false,
                root_min_width: px(144.),
                sub_min_width: px(144.),
                sub_align_offset: px(4.),
                check_at_start: false,
                label_text_sm: false,
                reopen_on_right_click: true,
            }
        );
    }

    #[test]
    fn anchor_is_the_pointer_or_the_trigger_corner() {
        let pointer = point(px(30.), px(40.));
        let trigger = Bounds::new(point(px(10.), px(20.)), size(px(320.), px(180.)));
        assert_eq!(
            anchor(Some(pointer), Some(trigger)),
            Some(Bounds::new(pointer, Size::default()))
        );
        assert_eq!(
            anchor(None, Some(trigger)),
            Some(Bounds::new(trigger.origin, Size::default()))
        );
        assert_eq!(anchor(None, None), None);
    }
}
