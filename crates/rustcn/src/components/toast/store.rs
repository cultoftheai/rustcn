//! The toasts of every [`Toaster`](super::Toaster): a GPUI global with the toasts, newest
//! first, their timers, and whether the pointer is over the stack.

use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{App, Global, Pixels, SharedString, Task};

use super::{Toast, ToastId, ToastKind};

/// How many toasts are drawn (Base UI's default `limit`).
pub(super) const LIMIT: usize = 3;

/// How long a toast stays open (Base UI's default `timeout`).
pub(super) const TIMEOUT: Duration = Duration::from_secs(5);

/// One open toast.
pub(super) struct Entry {
    pub(super) id: ToastId,
    pub(super) toast: Toast,
    /// The measured height of the content, without the border.
    pub(super) height: Rc<Cell<Option<Pixels>>>,
    /// The time left before the toast closes; `None` while a promise toast is pending.
    remaining: Option<Duration>,
    /// When the running timer started, and the timer. `None` while paused.
    running: Option<(Instant, Task<()>)>,
}

impl Entry {
    /// Stops the timer and keeps the time left.
    fn pause(&mut self, now: Instant) {
        if let Some((started, _)) = self.running.take() {
            let elapsed = now.saturating_duration_since(started);
            self.remaining = self
                .remaining
                .map(|remaining| remaining_after(remaining, elapsed));
        }
    }
}

/// The open toasts, newest first.
#[derive(Default)]
pub(super) struct ToastStore {
    next_id: u64,
    entries: Vec<Entry>,
    expanded: bool,
}

impl Global for ToastStore {}

impl ToastStore {
    /// The toasts that are drawn: the [`LIMIT`] newest.
    pub(super) fn visible(&self) -> &[Entry] {
        &self.entries[..self.entries.len().min(LIMIT)]
    }

    /// Whether the pointer is over the stack.
    pub(super) fn expanded(&self) -> bool {
        self.expanded
    }

    /// The ids of the open toasts, newest first.
    pub(super) fn ids(&self) -> Vec<ToastId> {
        self.entries.iter().map(|entry| entry.id).collect()
    }

    /// Puts `toast` in front of the others, without a running timer.
    fn insert(&mut self, toast: Toast) -> ToastId {
        let id = ToastId(self.next_id);
        self.next_id += 1;
        let remaining = (toast.kind != ToastKind::Loading).then_some(TIMEOUT);
        self.entries.insert(
            0,
            Entry {
                id,
                toast,
                height: Rc::default(),
                remaining,
                running: None,
            },
        );
        id
    }

    fn entry_mut(&mut self, id: ToastId) -> Option<&mut Entry> {
        self.entries.iter_mut().find(|entry| entry.id == id)
    }
}

/// Shows `toast` in front of the others and starts its timer.
pub(super) fn add(toast: Toast, cx: &mut App) -> ToastId {
    let id = cx.default_global::<ToastStore>().insert(toast);
    schedule(id, cx);
    cx.refresh_windows();
    id
}

/// Removes the toast `id`, which cancels its timer.
pub(super) fn close(id: ToastId, cx: &mut App) {
    let store = cx.default_global::<ToastStore>();
    store.entries.retain(|entry| entry.id != id);
    if store.entries.is_empty() {
        store.expanded = false;
    }
    cx.refresh_windows();
}

/// Turns the pending toast `id` into a `kind` toast with `description` and starts its timer.
/// Does nothing when the toast is closed.
pub(super) fn settle(id: ToastId, kind: ToastKind, description: SharedString, cx: &mut App) {
    let Some(entry) = cx.default_global::<ToastStore>().entry_mut(id) else {
        return;
    };
    entry.toast.kind = kind;
    entry.toast.description = Some(description);
    entry.remaining = Some(TIMEOUT);
    schedule(id, cx);
    cx.refresh_windows();
}

/// Records whether the pointer is over the stack: entering it pauses every timer, leaving it
/// starts them again with the time they had left.
pub(super) fn set_expanded(expanded: bool, cx: &mut App) {
    let now = cx.background_executor().now();
    let store = cx.default_global::<ToastStore>();
    if store.expanded == expanded {
        return;
    }
    store.expanded = expanded;
    if expanded {
        store.entries.iter_mut().for_each(|entry| entry.pause(now));
    } else {
        for id in cx.default_global::<ToastStore>().ids() {
            schedule(id, cx);
        }
    }
    cx.refresh_windows();
}

/// Starts the timer of the toast `id` with the time it has left, unless the stack is hovered,
/// the toast is pending or its timer already runs.
fn schedule(id: ToastId, cx: &mut App) {
    let store = cx.default_global::<ToastStore>();
    if store.expanded {
        return;
    }
    let Some(remaining) = store
        .entry_mut(id)
        .filter(|entry| entry.running.is_none())
        .and_then(|entry| entry.remaining)
    else {
        return;
    };
    let now = cx.background_executor().now();
    let task = cx.spawn(async move |cx| {
        cx.background_executor().timer(remaining).await;
        cx.update(|cx| close(id, cx)).ok();
    });
    if let Some(entry) = cx.global_mut::<ToastStore>().entry_mut(id) {
        entry.running = Some((now, task));
    }
}

/// The time left after `elapsed` of `remaining`, never below zero.
fn remaining_after(remaining: Duration, elapsed: Duration) -> Duration {
    remaining.saturating_sub(elapsed)
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;
    use crate::components::toast::Toaster;

    fn described(description: &'static str) -> Toast {
        Toast::new().description(description)
    }

    fn descriptions(entries: &[Entry]) -> Vec<Option<SharedString>> {
        entries
            .iter()
            .map(|entry| entry.toast.description.clone())
            .collect()
    }

    #[test]
    fn visible_toasts_are_the_three_newest() {
        let mut store = ToastStore::default();
        for description in ["first", "second", "third", "fourth"] {
            store.insert(described(description));
        }
        assert_eq!(store.ids().len(), 4);
        assert_eq!(
            descriptions(store.visible()),
            ["fourth", "third", "second"].map(|text| Some(text.into()))
        );
    }

    #[test]
    fn remaining_time_saturates() {
        let five = Duration::from_secs(5);
        assert_eq!(
            remaining_after(five, Duration::from_secs(1)),
            Duration::from_secs(4)
        );
        assert_eq!(
            remaining_after(five, Duration::from_secs(6)),
            Duration::ZERO
        );
    }

    /// A task that waits `ms` milliseconds and then returns `result`.
    fn delayed(
        ms: u64,
        result: Result<&'static str, &'static str>,
        cx: &mut TestAppContext,
    ) -> Task<Result<&'static str, &'static str>> {
        cx.update(|cx| {
            cx.spawn(async move |cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(ms))
                    .await;
                result
            })
        })
    }

    fn promise(task: Task<Result<&'static str, &'static str>>, cx: &mut TestAppContext) -> ToastId {
        cx.update(|cx| {
            Toaster::promise(
                task,
                "Creating event…",
                |name| format!("{name} created.").into(),
                |error| error.into(),
                cx,
            )
        })
    }

    /// The kind and description of the toast `id`, if it is open.
    fn shown(id: ToastId, cx: &mut TestAppContext) -> Option<(ToastKind, Option<SharedString>)> {
        cx.update(|cx| {
            cx.default_global::<ToastStore>()
                .entry_mut(id)
                .map(|entry| (entry.toast.kind, entry.toast.description.clone()))
        })
    }

    fn wait(ms: u64, cx: &mut TestAppContext) {
        cx.executor().advance_clock(Duration::from_millis(ms));
        cx.run_until_parked();
    }

    #[gpui::test]
    fn promise_settles_into_success(cx: &mut TestAppContext) {
        let task = delayed(2000, Ok("Event"), cx);
        let id = promise(task, cx);
        wait(1999, cx);
        assert_eq!(
            shown(id, cx),
            Some((ToastKind::Loading, Some("Creating event…".into())))
        );
        wait(1, cx);
        assert_eq!(
            shown(id, cx),
            Some((ToastKind::Success, Some("Event created.".into())))
        );
        wait(4999, cx);
        assert!(shown(id, cx).is_some());
        wait(1, cx);
        assert_eq!(shown(id, cx), None);
    }

    #[gpui::test]
    fn promise_settles_into_error(cx: &mut TestAppContext) {
        let task = delayed(2000, Err("Could not create event."), cx);
        let id = promise(task, cx);
        wait(2000, cx);
        assert_eq!(
            shown(id, cx),
            Some((ToastKind::Error, Some("Could not create event.".into())))
        );
    }

    #[gpui::test]
    fn pending_promise_toast_does_not_time_out(cx: &mut TestAppContext) {
        let task = delayed(60_000, Ok("Event"), cx);
        let id = promise(task, cx);
        wait(10_000, cx);
        assert_eq!(
            shown(id, cx).map(|(kind, _)| kind),
            Some(ToastKind::Loading)
        );
    }

    #[gpui::test]
    fn closed_promise_toast_stays_closed(cx: &mut TestAppContext) {
        let task = delayed(2000, Ok("Event"), cx);
        let id = promise(task, cx);
        wait(1000, cx);
        cx.update(|cx| Toaster::close(id, cx));
        wait(1000, cx);
        assert_eq!(shown(id, cx), None);
        assert!(cx.update(|cx| Toaster::toasts(cx)).is_empty());
    }
}
