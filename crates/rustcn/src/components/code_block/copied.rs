//! The copied state of a [`CodeBlockCopyButton`](super::CodeBlockCopyButton): a click writes
//! the value to the clipboard and shows the check icon for two seconds.

use std::time::Duration;

use gpui::{ClipboardItem, Context, SharedString, Task};

/// How long the button shows that it copied.
const COPIED_FOR: Duration = Duration::from_secs(2);

/// State of one copy button, kept while it is in the element tree.
pub(super) struct CopiedState {
    copied: bool,
    reset: Option<Task<()>>,
}

impl CopiedState {
    pub(super) fn new() -> Self {
        Self {
            copied: false,
            reset: None,
        }
    }

    /// Whether the button copied less than two seconds ago.
    pub(super) fn copied(&self) -> bool {
        self.copied
    }

    /// Writes `value` to the clipboard and shows the check for two seconds. A second copy
    /// restarts the two seconds.
    pub(super) fn copy(&mut self, value: SharedString, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(value.to_string()));
        self.copied = true;
        self.reset = Some(cx.spawn(async move |state, cx| {
            cx.background_executor().timer(COPIED_FOR).await;
            state
                .update(cx, |state, cx| {
                    state.copied = false;
                    cx.notify();
                })
                .ok();
        }));
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext, TestAppContext};

    use super::*;

    fn copied(state: &gpui::Entity<CopiedState>, cx: &mut TestAppContext) -> bool {
        state.read_with(cx, |state, _| state.copied())
    }

    #[gpui::test]
    fn copied_resets_after_two_seconds(cx: &mut TestAppContext) {
        let state = cx.new(|_| CopiedState::new());
        state.update(cx, |state, cx| state.copy("pnpm build".into(), cx));
        assert!(copied(&state, cx));
        assert_eq!(
            cx.read_from_clipboard().and_then(|item| item.text()),
            Some("pnpm build".to_string())
        );
        cx.executor().advance_clock(Duration::from_millis(1999));
        cx.run_until_parked();
        assert!(copied(&state, cx));
        cx.executor().advance_clock(Duration::from_millis(1));
        cx.run_until_parked();
        assert!(!copied(&state, cx));
    }

    #[gpui::test]
    fn second_copy_restarts_the_two_seconds(cx: &mut TestAppContext) {
        let state = cx.new(|_| CopiedState::new());
        state.update(cx, |state, cx| state.copy("a".into(), cx));
        cx.executor().advance_clock(Duration::from_millis(1500));
        state.update(cx, |state, cx| state.copy("b".into(), cx));
        cx.executor().advance_clock(Duration::from_millis(1500));
        cx.run_until_parked();
        assert!(copied(&state, cx));
        cx.executor().advance_clock(Duration::from_millis(500));
        cx.run_until_parked();
        assert!(!copied(&state, cx));
    }
}
