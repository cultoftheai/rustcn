//! The live examples shown on the documentation pages. Each one lives in its own file, whose
//! source is shown below the example, like the registry examples of the shadcn docs. Pages
//! show an example with `<ComponentPreview name="file_name" />`.

mod alert_action;
mod alert_basic;
mod alert_colors;
mod alert_demo;
mod alert_destructive;

use gpui::IntoElement;

use crate::model::{Example, Preview};

/// An example rendering a stateless element with the function of the same name as its module;
/// pass `cx` when that function takes `&App`.
macro_rules! element_example {
    ($module:ident) => {
        element_example!($module, |_, _| $module::$module().into_any_element())
    };
    ($module:ident, cx) => {
        element_example!($module, |_, cx| $module::$module(cx).into_any_element())
    };
    ($module:ident, $render:expr) => {
        Example {
            name: stringify!($module),
            source: include_str!(concat!(stringify!($module), ".rs")),
            preview: Preview::Element($render),
        }
    };
}

/// An example rendering a stateful view created with `$view::new(window, cx)`.
#[expect(
    unused_macros,
    reason = "kept for stateful examples (checkbox, input, dialog...); remove this attribute when the first one is added"
)]
macro_rules! view_example {
    ($module:ident, $view:ident) => {
        Example {
            name: stringify!($module),
            source: include_str!(concat!(stringify!($module), ".rs")),
            preview: Preview::View(|window, cx| {
                gpui::AppContext::new(cx, |cx| $module::$view::new(window, cx)).into()
            }),
        }
    };
}

/// Every example, in alphabetical order.
pub fn all() -> Vec<Example> {
    vec![
        element_example!(alert_action),
        element_example!(alert_basic),
        element_example!(alert_colors, cx),
        element_example!(alert_demo),
        element_example!(alert_destructive),
    ]
}
