//! `rustcn`: a port of shadcn/ui to GPUI.
//!
//! Every component is a builder: `Component::new()` followed by chainable setters
//! named like JSX attributes, so components work well with the `markup!` macro of
//! `rsmarkup`. Call [`init`] once at startup.

#[macro_use]
mod macros;

mod accordion;
mod alert;
mod alert_dialog;
mod assets;
mod badge;
mod button;
mod card;
mod checkbox;
mod dialog;
mod icon;
mod input;
mod label;
mod progress;
mod separator;
mod switch;
mod theme;

pub use accordion::{Accordion, AccordionItem};
pub use alert::{Alert, AlertVariant};
pub use alert_dialog::{AlertDialog, AlertDialogMedia, AlertDialogSize};
pub use assets::Assets;
pub use badge::{Badge, BadgeVariant};
pub use button::{Button, ButtonSize, ButtonVariant};
pub use card::{Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle};
pub use checkbox::Checkbox;
pub use dialog::Dialog;
pub use icon::{Icon, IconName};
pub use input::{Input, InputEvent, InputState};
pub use label::Label;
pub use progress::Progress;
pub use separator::{Separator, SeparatorOrientation};
pub use switch::Switch;
pub use theme::{ActiveTheme, Theme, ThemeMode};

use gpui::App;

/// Everything needed to build UIs with `rustcn` in one import.
pub mod prelude {
    pub use crate::{
        Accordion, AccordionItem, ActiveTheme, Alert, AlertDialog, AlertDialogMedia,
        AlertDialogSize, AlertVariant, Badge, BadgeVariant, Button, ButtonSize, ButtonVariant,
        Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle, Checkbox, Dialog,
        Icon, IconName, Input, InputEvent, InputState, Label, Progress, Separator,
        SeparatorOrientation, Switch, Theme, ThemeMode,
    };
}

/// Installs the light theme and registers the key bindings used by [`Input`].
pub fn init(cx: &mut App) {
    cx.set_global(Theme::light());
    input::bind_keys(cx);
    alert_dialog::bind_keys(cx);
}
