//! shadcn `<Toast>`: short messages that show at the bottom right of the window for a few
//! seconds.

use std::{cell::Cell, rc::Rc};

use gpui::{
    AnyElement, App, Canvas, Div, Empty, FontWeight, Hsla, Pixels, SharedString, Stateful, Task,
    Window, anchored, canvas, div, point, prelude::*, px, svg,
};

use crate::{
    components::{
        button::{Button, ButtonSize, ButtonVariant},
        spinner::Spinner,
    },
    icon::{Icon, IconName},
    overlay::top_layer,
    theme::{ActiveTheme, Theme, ThemeMode},
};

mod stack;
mod store;

use stack::{Slot, height_changed, stack};
use store::{Entry, ToastStore};

/// The status icon of a toast (shadcn `type`).
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    #[default]
    Default,
    Success,
    Info,
    Warning,
    Error,
    Loading,
}

/// The id of an open toast, returned by [`Toaster::add`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ToastId(u64);

type ActionHandler = Rc<dyn Fn(ToastId, &mut Window, &mut App)>;

/// The data of one toast: what [`Toaster::add`] shows.
#[derive(Default)]
pub struct Toast {
    title: Option<SharedString>,
    description: Option<SharedString>,
    kind: ToastKind,
    action: Option<(SharedString, ActionHandler)>,
}

impl Toast {
    /// Creates an empty default toast.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the title, in medium weight.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the description, muted, below the title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the status icon.
    pub fn kind(mut self, kind: ToastKind) -> Self {
        self.kind = kind;
        self
    }

    /// Adds an outline button with `label` after the text. `on_click` gets the id of the toast;
    /// the toast stays open unless the handler closes it.
    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        on_click: impl Fn(ToastId, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some((label.into(), Rc::new(on_click)));
        self
    }
}

/// Draws the open toasts at the bottom right of the window. Render one at the root of the
/// window, after the content.
#[derive(IntoElement, Default)]
pub struct Toaster;

impl Toaster {
    /// Creates the toaster.
    pub fn new() -> Self {
        Self
    }

    /// Shows `toast` in front of the others for 5 seconds and returns its id (shadcn
    /// `toast.add`).
    pub fn add(toast: Toast, cx: &mut App) -> ToastId {
        store::add(toast, cx)
    }

    /// Removes the toast `id`. Does nothing when it is already gone (shadcn `toast.close`).
    pub fn close(id: ToastId, cx: &mut App) {
        store::close(id, cx)
    }

    /// Shows a loading toast with the description `loading` until `task` ends, then turns it
    /// into a success toast with the description `success(value)` or an error toast with
    /// `error(err)` (shadcn `toast.promise`).
    pub fn promise<T: 'static, E: 'static>(
        task: Task<Result<T, E>>,
        loading: impl Into<SharedString>,
        success: impl FnOnce(T) -> SharedString + 'static,
        error: impl FnOnce(E) -> SharedString + 'static,
        cx: &mut App,
    ) -> ToastId {
        let id = store::add(
            Toast::new().kind(ToastKind::Loading).description(loading),
            cx,
        );
        cx.spawn(async move |cx| {
            let (kind, description) = match task.await {
                Ok(value) => (ToastKind::Success, success(value)),
                Err(err) => (ToastKind::Error, error(err)),
            };
            cx.update(|cx| store::settle(id, kind, description, cx))
                .ok();
        })
        .detach();
        id
    }

    /// The ids of the open toasts, newest first (shadcn `useToastManager().toasts`).
    pub fn toasts(cx: &App) -> Vec<ToastId> {
        cx.try_global::<ToastStore>()
            .map(ToastStore::ids)
            .unwrap_or_default()
    }
}

impl RenderOnce for Toaster {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Some(store) = cx
            .try_global::<ToastStore>()
            .filter(|store| !store.visible().is_empty())
        else {
            return Empty.into_any_element();
        };
        let viewport = window.viewport_size();
        let (x, width) = frame(viewport.width);
        let entries = store.visible();
        let heights: Vec<Pixels> = entries
            .iter()
            .filter_map(|entry| entry.height.get())
            .map(|height| height + px(2.))
            .collect();
        let layout = stack(&heights, store.expanded(), width);
        let toasts = place(entries, layout.slots, width, cx.theme());
        let container = stack_container(width, layout.height).children(toasts.into_iter().rev());
        let origin = point(x, viewport.height - px(16.) - layout.height);
        top_layer(anchored().position(origin).child(container))
            .with_priority(3)
            .into_any_element()
    }
}

/// The left edge and the width of the stack (`ToastViewport`): 384px wide and 16px from the
/// right from the `sm` breakpoint (640px), else centered with 16px margins.
fn frame(viewport_width: Pixels) -> (Pixels, Pixels) {
    if viewport_width >= px(640.) {
        (viewport_width - px(16.) - px(384.), px(384.))
    } else {
        let width = (viewport_width - px(32.)).min(px(384.));
        ((viewport_width - width) / 2., width)
    }
}

/// The toasts at their slots, front toast first. A toast that is not measured yet takes no
/// slot: it is drawn invisible, to be measured.
fn place(entries: &[Entry], slots: Vec<Slot>, width: Pixels, theme: &Theme) -> Vec<Stateful<Div>> {
    let mut slots = slots.into_iter();
    entries
        .iter()
        .map(|entry| match entry.height.get().and(slots.next()) {
            Some(slot) => toast_box(entry, slot, width, theme),
            None => toast_box(entry, unmeasured_slot(width), width, theme).opacity(0.),
        })
        .collect()
}

/// The slot of a toast that is not measured yet: full width, at the top of the stack.
fn unmeasured_slot(width: Pixels) -> Slot {
    Slot {
        top: px(0.),
        inset: px(0.),
        width,
        height: px(0.),
        content_visible: false,
    }
}

/// The element that holds the toasts. It takes the pointer, and hovering it expands the stack.
fn stack_container(width: Pixels, height: Pixels) -> Stateful<Div> {
    div()
        .id("toaster")
        .relative()
        .w(width)
        .h(height)
        .occlude()
        .on_hover(|hovered, _, cx| store::set_expanded(*hovered, cx))
}

/// One toast (shadcn `Toast`) at `slot`.
fn toast_box(entry: &Entry, slot: Slot, width: Pixels, theme: &Theme) -> Stateful<Div> {
    div()
        .id(("toast", index(entry.id)))
        .absolute()
        .top(slot.top)
        .left(slot.inset)
        .w(slot.width)
        .h(slot.height)
        .overflow_hidden()
        .rounded(theme.radius_2xl)
        .border_1()
        .border_color(theme.border)
        .bg(theme.popover)
        .text_color(theme.popover_foreground)
        .shadow_lg()
        .child(content(entry, slot, width, theme))
}

/// The row of the toast (shadcn `ToastContent`) at its natural height and the full width,
/// whatever the size of its box, with the probe that measures it.
fn content(entry: &Entry, slot: Slot, width: Pixels, theme: &Theme) -> Div {
    let (id, toast, interactive) = (entry.id, &entry.toast, slot.content_visible);
    div()
        .absolute()
        .top_0()
        .left(-slot.inset)
        .w(width - px(2.))
        .flex()
        .items_center()
        .gap_3()
        .p_4()
        .overflow_hidden()
        .text_size(theme.text_sm)
        .line_height(px(20.))
        .when(!interactive, |content| content.opacity(0.))
        .children(icon(toast.kind, id, theme))
        .child(text(toast, theme))
        .children(action_button(toast, id, interactive))
        .child(close_button(id, interactive, theme))
        .child(content_probe(entry.height.clone()))
}

/// The status icon of the toast (shadcn `ToastIcon`), if its kind has one.
fn icon(kind: ToastKind, id: ToastId, theme: &Theme) -> Option<AnyElement> {
    let name = icon_name(kind)?;
    let color = icon_color(kind, theme);
    Some(match kind {
        ToastKind::Loading => Spinner::new()
            .id(("toast-spinner", index(id)))
            .icon(name)
            .text_color(color)
            .into_any_element(),
        _ => Icon::new(name).text_color(color).into_any_element(),
    })
}

/// The title and the description, each left out when it is not set.
fn text(toast: &Toast, theme: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap_1()
        .children(
            toast
                .title
                .clone()
                .map(|title| div().font_weight(FontWeight::MEDIUM).child(title)),
        )
        .children(
            toast
                .description
                .clone()
                .map(|description| div().text_color(theme.muted_foreground).child(description)),
        )
}

/// The outline action button (shadcn `ToastAction`), if the toast has an action.
fn action_button(toast: &Toast, id: ToastId, interactive: bool) -> Option<Button> {
    let (label, handler) = toast.action.clone()?;
    let button = Button::new()
        .id(("toast-action", index(id)))
        .variant(ButtonVariant::Outline)
        .size(ButtonSize::Small)
        .child(label);
    Some(button.when(interactive, |button| {
        button.on_click(move |_, window, cx| handler(id, window, cx))
    }))
}

/// The ghost `icon-sm` close button (shadcn `ToastClose`). Its X turns from muted to the
/// foreground color when it is hovered, which a [`Button`] cannot do.
fn close_button(id: ToastId, interactive: bool, theme: &Theme) -> Stateful<Div> {
    let group = SharedString::from(format!("toast-close-{}", index(id)));
    let (hover, foreground) = (close_hover_background(theme), theme.foreground);
    div()
        .id(("toast-close", index(id)))
        .group(group.clone())
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(28.))
        .rounded(theme.radius_md)
        .hover(move |style| style.bg(hover))
        .active(|style| style.top(px(1.)))
        .when(interactive, |button| {
            button.on_click(move |_, _, cx| store::close(id, cx))
        })
        .child(
            svg()
                .path(IconName::X.path())
                .size(px(16.))
                .text_color(theme.muted_foreground)
                .group_hover(group, move |style| style.text_color(foreground)),
        )
}

/// The ghost hover background: `hover:bg-muted`, `dark:hover:bg-muted/50`.
fn close_hover_background(theme: &Theme) -> Hsla {
    match theme.mode() {
        ThemeMode::Light => theme.muted,
        ThemeMode::Dark => theme.muted.opacity(0.5),
    }
}

/// An empty layer over the content that stores its height and asks for a new frame when it
/// changes.
fn content_probe(stored: Rc<Cell<Option<Pixels>>>) -> Canvas<()> {
    canvas(
        move |bounds, window, _| {
            if height_changed(stored.get(), bounds.size.height) {
                stored.set(Some(bounds.size.height));
                window.request_animation_frame();
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// The icon of each kind (shadcn `ToastIcon`): none for the default kind.
fn icon_name(kind: ToastKind) -> Option<IconName> {
    match kind {
        ToastKind::Default => None,
        ToastKind::Success => Some(IconName::CircleCheck),
        ToastKind::Info => Some(IconName::Info),
        ToastKind::Warning => Some(IconName::TriangleAlert),
        ToastKind::Error => Some(IconName::OctagonX),
        ToastKind::Loading => Some(IconName::LoaderCircle),
    }
}

/// The color of the icon: `text-destructive` for errors, the text color otherwise.
fn icon_color(kind: ToastKind, theme: &Theme) -> Hsla {
    match kind {
        ToastKind::Error => theme.destructive,
        _ => theme.popover_foreground,
    }
}

/// The number of a toast id, for the element ids of its parts.
fn index(id: ToastId) -> usize {
    id.0 as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toast_setters_store_values() {
        let toast = Toast::new()
            .title("Event created")
            .description("Sunday, December 3 at 9:00 AM")
            .kind(ToastKind::Success)
            .action("Undo", |_, _, _| {});
        assert_eq!(toast.title, Some("Event created".into()));
        assert_eq!(
            toast.description,
            Some("Sunday, December 3 at 9:00 AM".into())
        );
        assert_eq!(toast.kind, ToastKind::Success);
        assert_eq!(toast.action.map(|(label, _)| label), Some("Undo".into()));
    }

    #[test]
    fn toast_defaults_are_empty() {
        let toast = Toast::new();
        assert_eq!(toast.kind, ToastKind::Default);
        assert!(toast.title.is_none());
        assert!(toast.description.is_none());
        assert!(toast.action.is_none());
    }

    #[test]
    fn kind_icons_match_shadcn() {
        let theme = Theme::light();
        let cases = [
            (ToastKind::Default, None, theme.popover_foreground),
            (
                ToastKind::Success,
                Some(IconName::CircleCheck),
                theme.popover_foreground,
            ),
            (
                ToastKind::Info,
                Some(IconName::Info),
                theme.popover_foreground,
            ),
            (
                ToastKind::Warning,
                Some(IconName::TriangleAlert),
                theme.popover_foreground,
            ),
            (
                ToastKind::Error,
                Some(IconName::OctagonX),
                theme.destructive,
            ),
            (
                ToastKind::Loading,
                Some(IconName::LoaderCircle),
                theme.popover_foreground,
            ),
        ];
        for (kind, name, color) in cases {
            assert_eq!(
                (icon_name(kind), icon_color(kind, &theme)),
                (name, color),
                "{kind:?}"
            );
        }
    }

    #[test]
    fn close_button_hover_is_ghost_hover() {
        let (light, dark) = (Theme::light(), Theme::dark());
        assert_eq!(close_hover_background(&light), light.muted);
        assert_eq!(close_hover_background(&dark), dark.muted.opacity(0.5));
    }

    #[test]
    fn frame_follows_sm_breakpoint() {
        let cases = [
            (1024., (624., 384.)),
            (640., (240., 384.)),
            (400., (16., 368.)),
            (600., (108., 384.)),
        ];
        for (viewport, (x, width)) in cases {
            assert_eq!(frame(px(viewport)), (px(x), px(width)), "{viewport}");
        }
    }
}
