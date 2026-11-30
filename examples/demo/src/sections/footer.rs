//! The keyboard shortcut hints at the bottom of the page.

use gpui::{Div, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

#[cfg(target_os = "macos")]
const SHORTCUTS: [(&str, &str); 4] = [
    ("⌘ ⇧ T", "Toggle theme"),
    ("⌘ ⌫", "Clear done todos"),
    ("Esc", "Close dialog"),
    ("⌘ Q", "Quit"),
];

#[cfg(not(target_os = "macos"))]
const SHORTCUTS: [(&str, &str); 4] = [
    ("Ctrl Shift T", "Toggle theme"),
    ("Ctrl Backspace", "Clear done todos"),
    ("Esc", "Close dialog"),
    ("Ctrl Q", "Quit"),
];

/// A separator followed by the list of shortcuts.
pub fn footer(theme: &Theme) -> Div {
    markup! {
        <div flex flex_col gap_4 pt_4>
            <Separator />
            <div flex flex_wrap justify_center gap_6 text_xs text_color={theme.muted_foreground}>
                for (keys, action) in SHORTCUTS {
                    <div flex items_center gap_2>
                        {key_cap(keys, theme)}
                        {action}
                    </div>
                }
            </div>
        </div>
    }
}

fn key_cap(keys: &'static str, theme: &Theme) -> Div {
    markup! {
        <div
            px_1p5
            py_0p5
            rounded={theme.radius_sm}
            border_1
            border_color={theme.border}
            bg={theme.muted}
            text_color={theme.foreground}
        >
            {keys}
        </div>
    }
}
