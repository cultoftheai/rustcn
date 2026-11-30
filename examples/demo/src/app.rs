//! The root view: owns the state of every section and handles the demo's actions.

use gpui::{
    App, Context, Entity, FocusHandle, Focusable, IntoElement, Render, Window, div, prelude::*, px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use crate::sections::{badges, footer, form::Form, header, todos::Todos};
use crate::{ClearDone, CloseDialog, ToggleTheme};

/// The demo window's root view.
pub struct Demo {
    focus_handle: FocusHandle,
    pub(crate) clicks: usize,
    pub(crate) form: Form,
    pub(crate) todo_input: Entity<InputState>,
    pub(crate) todos: Todos,
}

impl Demo {
    /// Creates the view with its input entities and the subscription that adds todos on Enter.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let todo_input = cx.new(|cx| InputState::new(window, cx));
        cx.subscribe(&todo_input, Self::on_todo_input).detach();
        Self {
            focus_handle: cx.focus_handle(),
            clicks: 0,
            form: Form::new(window, cx),
            todo_input,
            todos: Todos::with_examples(),
        }
    }

    /// Turns an update of this view into a `Checkbox` / `Switch` change handler.
    pub(crate) fn on_toggle(
        cx: &Context<Self>,
        update: impl Fn(&mut Self, bool) + 'static,
    ) -> impl Fn(bool, &mut Window, &mut App) + 'static {
        let view = cx.weak_entity();
        move |checked, _, cx| {
            view.update(cx, |this, cx| {
                update(this, checked);
                cx.notify();
            })
            .ok();
        }
    }

    fn toggle_theme(&mut self, _: &ToggleTheme, _: &mut Window, cx: &mut Context<Self>) {
        Theme::toggle(cx);
    }

    fn clear_done(&mut self, _: &ClearDone, _: &mut Window, cx: &mut Context<Self>) {
        self.clear_done_todos(cx);
    }

    fn close_dialog(&mut self, _: &CloseDialog, _: &mut Window, cx: &mut Context<Self>) {
        self.dismiss_dialog(cx);
    }
}

impl Focusable for Demo {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        markup! {
            <div
                id="root"
                key_context="Demo"
                track_focus={&self.focus_handle}
                on_action={cx.listener(Self::toggle_theme)}
                on_action={cx.listener(Self::clear_done)}
                on_action={cx.listener(Self::close_dialog)}
                size_full
                overflow_y_scroll
                bg={theme.background}
                text_color={theme.foreground}
            >
                <div flex flex_col gap_10 w_full max_w={px(1120.)} mx_auto px_10 py_12>
                    {header(theme)}
                    {self.render_buttons(cx)}
                    {badges(theme)}
                    <div flex flex_wrap items_start gap_6>
                        {self.render_form(cx)}
                        {self.render_todos(cx)}
                    </div>
                    {footer(theme)}
                </div>
                {self.render_dialog(cx)}
            </div>
        }
    }
}
