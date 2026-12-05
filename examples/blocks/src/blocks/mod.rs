//! The blocks, one per module: `<block_with_underscores>/mod.rs` holds the view of the block.

use gpui::{AnyView, App, Window, prelude::*};

/// Creates the view of a block in a window.
pub type BlockFactory = fn(&mut Window, &mut App) -> AnyView;

/// Declares the block modules and lists them in [`all`].
macro_rules! blocks {
    ($($name:literal => $module:ident::$view:ident),* $(,)?) => {
        $(mod $module;)*

        /// Every block: its shadcn name, as in `https://ui.shadcn.com/preview/base/<name>`, and
        /// the factory of its view.
        pub fn all() -> [(&'static str, BlockFactory); [$($name),*].len()] {
            [$(($name, |window, cx| cx.new(|cx| $module::$view::new(window, cx)).into())),*]
        }
    };
}

blocks! {
    "data-table" => data_table::DataTableBlock,
    "login-01" => login_01::Login01,
    "login-02" => login_02::Login02,
    "login-03" => login_03::Login03,
    "login-04" => login_04::Login04,
    "login-05" => login_05::Login05,
"dashboard-01" => dashboard_01::Dashboard01,
    "placeholder" => placeholder::Placeholder,
    "sidebar-07" => sidebar_07::Sidebar07,
    "signup-01" => signup_01::Signup01,
}
