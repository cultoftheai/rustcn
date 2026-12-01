//! shadcn `<AlertDialog>`: a modal dialog that interrupts the user for a response.

use std::{panic::Location, rc::Rc, time::Duration};

use gpui::{
    Animation, AnimationExt, AnyElement, App, BoxShadow, Context, Div, ElementId, Empty, Entity,
    FocusHandle, FontWeight, Pixels, Size, StyleRefinement, Task, Window, anchored, black,
    deferred, div, point, prelude::*, px,
};

use crate::components::button::{Button, ButtonVariant};
use crate::theme::{ActiveTheme, Theme};

gpui::actions!(alert_dialog, [Close]);

const KEY_CONTEXT: &str = "AlertDialog";
const FADE: Duration = Duration::from_millis(100);

/// Binds the Escape key that closes an open [`AlertDialog`].
pub(crate) fn bind_keys(cx: &mut App) {
    cx.bind_keys([gpui::KeyBinding::new("escape", Close, Some(KEY_CONTEXT))]);
}

/// Size of an [`AlertDialog`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlertDialogSize {
    #[default]
    Default,
    Small,
}

type CloseHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// A modal alert dialog. It is controlled: keep `open` in your view and set it to false in
/// `on_close`. It covers the window with a backdrop, centers its panel and fades in and out.
#[derive(IntoElement)]
pub struct AlertDialog {
    id: ElementId,
    open: bool,
    size: AlertDialogSize,
    media: Option<AlertDialogMedia>,
    title: Option<AnyElement>,
    description: Option<AnyElement>,
    cancel: Option<AnyElement>,
    action: Option<AnyElement>,
    on_close: Option<CloseHandler>,
    style: StyleRefinement,
}

impl_styled!(AlertDialog);

impl Default for AlertDialog {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl AlertDialog {
    /// Creates a closed default dialog identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            open: false,
            size: AlertDialogSize::default(),
            media: None,
            title: None,
            description: None,
            cancel: None,
            action: None,
            on_close: None,
            style: StyleRefinement::default(),
        }
    }

    /// Overrides the element id, which keys the dialog state and its animations.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Shows or hides the dialog.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the size.
    pub fn size(mut self, size: AlertDialogSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the media square shown above or left of the title.
    pub fn media(mut self, media: AlertDialogMedia) -> Self {
        self.media = Some(media);
        self
    }

    /// Sets the title.
    pub fn title(mut self, title: impl IntoElement) -> Self {
        self.title = Some(title.into_any_element());
        self
    }

    /// Sets the description shown below the title.
    pub fn description(mut self, description: impl IntoElement) -> Self {
        self.description = Some(description.into_any_element());
        self
    }

    /// Sets the label of the outline cancel button, which calls `on_close`.
    pub fn cancel(mut self, cancel: impl IntoElement) -> Self {
        self.cancel = Some(cancel.into_any_element());
        self
    }

    /// Sets the action element shown after the cancel button. The dialog adds no behavior to it.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }

    /// Sets the handler called by the cancel button and by Escape. Set `open` to false in it.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for AlertDialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| DialogState::new(cx));
        let phase = sync_phase(&state, self.open, window, cx);
        if phase == Phase::Closed {
            return Empty.into_any_element();
        }
        let interactive = phase == Phase::Open;
        let handle = state.read(cx).handle.clone();
        let viewport = window.viewport_size();
        let id = self.id.clone();
        let panel = self.panel(interactive, &handle, viewport.width, cx.theme());
        let backdrop = fade(&id, backdrop(viewport, interactive).child(panel), phase);
        deferred(anchored().position(point(px(0.), px(0.))).child(backdrop))
            .with_priority(1)
            .into_any_element()
    }
}

impl AlertDialog {
    fn panel(
        self,
        interactive: bool,
        handle: &FocusHandle,
        viewport_width: Pixels,
        theme: &Theme,
    ) -> Div {
        let Self {
            id,
            size,
            media,
            title,
            description,
            cancel,
            action,
            on_close,
            style,
            ..
        } = self;
        let layout = layout(size, viewport_width);
        let on_close = on_close.filter(|_| interactive);
        let mut panel = div()
            .w(layout.max_width.min(viewport_width))
            .flex()
            .flex_col()
            .gap_4()
            .p_4()
            .rounded(theme.radius_xl)
            .bg(theme.popover)
            .text_color(theme.popover_foreground)
            .shadow(ring(theme))
            .when(interactive, |panel| {
                panel.occlude().key_context(KEY_CONTEXT).track_focus(handle)
            })
            .when_some(on_close.clone(), |panel, handler| {
                panel.on_action(move |_: &Close, window, cx| handler(window, cx))
            });
        panel.style().refine(&style);
        let cancel = cancel.map(|label| cancel_button(&id, label, on_close));
        panel
            .children(header(media, title, description, layout.centered, theme))
            .children(footer(cancel, action, layout.footer, theme))
    }
}

/// Visibility of an [`AlertDialog`]: the fade-out keeps the dialog for 100ms after it closes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Closed,
    Open,
    Closing,
}

/// The phase after a render with `open`: a closing dialog stays until its timer ends it.
fn next_phase(phase: Phase, open: bool) -> Phase {
    match (open, phase) {
        (true, _) => Phase::Open,
        (false, Phase::Closed) => Phase::Closed,
        (false, _) => Phase::Closing,
    }
}

/// State kept while the dialog is in the element tree.
struct DialogState {
    handle: FocusHandle,
    restore: Option<FocusHandle>,
    phase: Phase,
    closing: Option<Task<()>>,
}

impl DialogState {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            handle: cx.focus_handle(),
            restore: None,
            phase: Phase::Closed,
            closing: None,
        }
    }
}

fn sync_phase(state: &Entity<DialogState>, open: bool, window: &mut Window, cx: &mut App) -> Phase {
    let current = state.read(cx).phase;
    let next = next_phase(current, open);
    if next != current {
        enter(state, next, window, cx);
    }
    next
}

fn enter(state: &Entity<DialogState>, phase: Phase, window: &mut Window, cx: &mut App) {
    match phase {
        Phase::Open => open(state, window, cx),
        Phase::Closing => close(state, window, cx),
        Phase::Closed => {}
    }
}

fn open(state: &Entity<DialogState>, window: &mut Window, cx: &mut App) {
    let restore = window.focused(cx);
    let handle = state.read(cx).handle.clone();
    window.focus(&handle);
    state.update(cx, |state, _| {
        state.restore = restore;
        state.closing = None;
        state.phase = Phase::Open;
    });
}

fn close(state: &Entity<DialogState>, window: &mut Window, cx: &mut App) {
    let restore = state.update(cx, |state, _| state.restore.take());
    if let Some(restore) = restore {
        window.focus(&restore);
    }
    let timer = window.spawn(cx, {
        let state = state.clone();
        async move |cx| {
            cx.background_executor().timer(FADE).await;
            state
                .update(cx, |state, cx| {
                    state.phase = Phase::Closed;
                    cx.notify();
                })
                .ok();
        }
    });
    state.update(cx, |state, _| {
        state.closing = Some(timer);
        state.phase = Phase::Closing;
    });
}

fn backdrop(viewport: Size<Pixels>, interactive: bool) -> Div {
    let backdrop = div()
        .w(viewport.width)
        .h(viewport.height)
        .flex()
        .items_center()
        .justify_center()
        .bg(black().opacity(0.1));
    if interactive {
        backdrop.occlude()
    } else {
        backdrop
    }
}

fn fade(id: &ElementId, backdrop: Div, phase: Phase) -> AnyElement {
    match phase {
        Phase::Closing => backdrop
            .with_animation(
                ElementId::NamedChild(Box::new(id.clone()), "fade-out".into()),
                Animation::new(FADE),
                |backdrop, delta| backdrop.opacity(1. - delta),
            )
            .into_any_element(),
        _ => backdrop
            .with_animation(
                ElementId::NamedChild(Box::new(id.clone()), "fade-in".into()),
                Animation::new(FADE),
                |backdrop, delta| backdrop.opacity(delta),
            )
            .into_any_element(),
    }
}

fn ring(theme: &Theme) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: theme.foreground.opacity(0.1),
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(1.),
    }]
}

fn cancel_button(id: &ElementId, label: AnyElement, on_close: Option<CloseHandler>) -> AnyElement {
    Button::new()
        .id(ElementId::NamedChild(Box::new(id.clone()), "cancel".into()))
        .variant(ButtonVariant::Outline)
        .when_some(on_close, |button, handler| {
            button.on_click(move |_, window, cx| handler(window, cx))
        })
        .child(label)
        .into_any_element()
}

/// Width, alignment and footer layout of a dialog for a viewport.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Layout {
    max_width: Pixels,
    centered: bool,
    footer: FooterLayout,
}

/// How the footer places its cancel and action elements.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FooterLayout {
    End,
    Columns,
    Stack,
}

/// The layout of a dialog: `Default` is wide (at least 640px, the `sm:` breakpoint) from 384px
/// with a left header and right-aligned buttons; narrower it is 320px, centered, with stacked
/// buttons. `Small` is always 320px, centered, with two equal footer columns.
fn layout(size: AlertDialogSize, viewport_width: Pixels) -> Layout {
    let wide = viewport_width >= px(640.);
    match (size, wide) {
        (AlertDialogSize::Default, true) => Layout {
            max_width: px(384.),
            centered: false,
            footer: FooterLayout::End,
        },
        (AlertDialogSize::Default, false) => Layout {
            max_width: px(320.),
            centered: true,
            footer: FooterLayout::Stack,
        },
        (AlertDialogSize::Small, _) => Layout {
            max_width: px(320.),
            centered: true,
            footer: FooterLayout::Columns,
        },
    }
}

fn header(
    media: Option<AlertDialogMedia>,
    title: Option<AnyElement>,
    description: Option<AnyElement>,
    centered: bool,
    theme: &Theme,
) -> Option<Div> {
    if media.is_none() && title.is_none() && description.is_none() {
        return None;
    }
    let text = div()
        .flex()
        .flex_col()
        .gap_1p5()
        .children(title.map(|title| {
            div()
                .text_size(theme.text_base)
                .font_weight(FontWeight::MEDIUM)
                .child(title)
        }))
        .children(description.map(|description| {
            div()
                .text_size(theme.text_sm)
                .text_color(theme.muted_foreground)
                .child(description)
        }));
    Some(if centered {
        div()
            .flex()
            .flex_col()
            .items_center()
            .text_center()
            .gap_1p5()
            .children(media)
            .child(text.w_full())
    } else {
        div()
            .flex()
            .items_start()
            .gap_4()
            .children(media)
            .child(text.flex_1().min_w_0())
    })
}

fn footer(
    cancel: Option<AnyElement>,
    action: Option<AnyElement>,
    layout: FooterLayout,
    theme: &Theme,
) -> Option<Div> {
    if cancel.is_none() && action.is_none() {
        return None;
    }
    let footer = div()
        .flex()
        .gap_2()
        .mx(px(-16.))
        .mb(px(-16.))
        .p_4()
        .rounded_b(theme.radius_xl)
        .border_t_1()
        .border_color(theme.border)
        .bg(theme.muted.opacity(0.5));
    Some(match layout {
        FooterLayout::End => footer.justify_end().children(cancel).children(action),
        FooterLayout::Stack => footer.flex_col_reverse().children(cancel).children(action),
        FooterLayout::Columns => footer
            .child(div().flex_1().flex().flex_col().children(cancel))
            .child(div().flex_1().flex().flex_col().children(action)),
    })
}

/// The icon square of an [`AlertDialog`]: a 40px muted square that takes children and style.
#[derive(IntoElement, Default)]
pub struct AlertDialogMedia {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(AlertDialogMedia);
impl_parent_element!(AlertDialogMedia);

impl AlertDialogMedia {
    /// Creates an empty media square.
    pub fn new() -> Self {
        Self::default()
    }
}

impl RenderOnce for AlertDialogMedia {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let mut root = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(40.))
            .mb_2()
            .rounded(theme.radius_md)
            .bg(theme.muted);
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setters_store_values() {
        let dialog = AlertDialog::new()
            .id("confirm")
            .open(true)
            .size(AlertDialogSize::Small)
            .media(AlertDialogMedia::new().child("icon"))
            .title("Title")
            .description("Description")
            .cancel("Cancel")
            .action("Continue")
            .on_close(|_, _| {});
        assert_eq!(dialog.id, ElementId::Name("confirm".into()));
        assert!(dialog.open);
        assert_eq!(dialog.size, AlertDialogSize::Small);
        assert!(dialog.media.is_some());
        assert!(dialog.title.is_some());
        assert!(dialog.description.is_some());
        assert!(dialog.cancel.is_some());
        assert!(dialog.action.is_some());
        assert!(dialog.on_close.is_some());
        assert_eq!(AlertDialogMedia::new().child("icon").children.len(), 1);
    }

    #[test]
    fn defaults_are_closed_and_default_sized() {
        let dialog = AlertDialog::new();
        assert!(!dialog.open);
        assert_eq!(dialog.size, AlertDialogSize::Default);
    }

    #[test]
    fn phase_follows_open() {
        assert_eq!(next_phase(Phase::Closed, true), Phase::Open);
        assert_eq!(next_phase(Phase::Open, true), Phase::Open);
        assert_eq!(next_phase(Phase::Closing, true), Phase::Open);
        assert_eq!(next_phase(Phase::Open, false), Phase::Closing);
        assert_eq!(next_phase(Phase::Closing, false), Phase::Closing);
        assert_eq!(next_phase(Phase::Closed, false), Phase::Closed);
    }

    #[test]
    fn layout_follows_size_and_viewport() {
        let wide = px(1024.);
        let narrow = px(480.);
        assert_eq!(
            layout(AlertDialogSize::Default, wide),
            Layout {
                max_width: px(384.),
                centered: false,
                footer: FooterLayout::End
            }
        );
        assert_eq!(
            layout(AlertDialogSize::Default, narrow),
            Layout {
                max_width: px(320.),
                centered: true,
                footer: FooterLayout::Stack
            }
        );
        assert_eq!(
            layout(AlertDialogSize::Small, wide),
            Layout {
                max_width: px(320.),
                centered: true,
                footer: FooterLayout::Columns
            }
        );
        assert_eq!(
            layout(AlertDialogSize::Small, narrow),
            Layout {
                max_width: px(320.),
                centered: true,
                footer: FooterLayout::Columns
            }
        );
    }
}
