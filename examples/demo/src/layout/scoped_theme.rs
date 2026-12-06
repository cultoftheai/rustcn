//! A theme for one subtree, like a `theme-*` class on an element in the shadcn docs.

use std::{mem, panic::Location};

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, Empty, GlobalElementId, InspectorElementId,
    IntoElement, LayoutId, Pixels, Window, rgb,
};
use rustcn::prelude::*;

/// Builds the child of a [`ScopedTheme`] once its theme is installed.
pub type BuildChild = Box<dyn FnOnce(&mut Window, &mut App) -> AnyElement>;

/// The current theme with the blue primary, chart and sidebar primary colors of shadcn's
/// `theme-blue` (`apps/v4/app/legacy-themes.css`).
pub fn blue_theme(theme: &Theme) -> Theme {
    let mut blue = theme.clone();
    blue.primary = rgb(0x1447e6).into();
    blue.primary_foreground = rgb(0xeff6ff).into();
    blue.chart_1 = rgb(0x8ec5ff).into();
    blue.chart_2 = rgb(0x2b7fff).into();
    blue.chart_3 = rgb(0x155dfc).into();
    blue.chart_4 = rgb(0x1447e6).into();
    blue.chart_5 = rgb(0x193cb8).into();
    blue.sidebar_primary = match theme.mode() {
        ThemeMode::Light => rgb(0x155dfc).into(),
        ThemeMode::Dark => rgb(0x2b7fff).into(),
    };
    blue.sidebar_primary_foreground = rgb(0xeff6ff).into();
    blue
}

/// Builds, lays out and paints its child with `theme` as the global [`Theme`], then puts the
/// window's theme back. It adds no layout node. Overlays the child defers, such as popovers
/// and tooltips, are drawn after it and use the window's theme.
pub struct ScopedTheme {
    theme: Theme,
    build: Option<BuildChild>,
}

impl ScopedTheme {
    pub fn new(theme: Theme, build: BuildChild) -> Self {
        Self {
            theme,
            build: Some(build),
        }
    }
}

/// Runs `f` with `theme` as the global theme.
fn with_theme<R>(theme: &Theme, cx: &mut App, f: impl FnOnce(&mut App) -> R) -> R {
    let saved = mem::replace(cx.global_mut::<Theme>(), theme.clone());
    let result = f(cx);
    *cx.global_mut::<Theme>() = saved;
    result
}

impl IntoElement for ScopedTheme {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for ScopedTheme {
    type RequestLayoutState = AnyElement;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, AnyElement) {
        let build = self.build.take();
        with_theme(&self.theme, cx, |cx| {
            let mut child =
                build.map_or_else(|| Empty.into_any_element(), |build| build(window, cx));
            (child.request_layout(window, cx), child)
        })
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        child: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        with_theme(&self.theme, cx, |cx| child.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        child: &mut AnyElement,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        with_theme(&self.theme, cx, |cx| child.paint(window, cx));
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, rc::Rc};

    use gpui::{Context, Hsla, Render, TestAppContext, div, prelude::*};

    use super::*;

    struct BlueView(Rc<Cell<Option<Hsla>>>);

    impl Render for BlueView {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let seen = self.0.clone();
            div().child(ScopedTheme::new(
                blue_theme(cx.theme()),
                Box::new(move |_, cx| {
                    seen.set(Some(cx.theme().primary));
                    div().into_any_element()
                }),
            ))
        }
    }

    #[gpui::test]
    fn the_child_sees_the_scoped_theme_and_the_window_keeps_its_own(cx: &mut TestAppContext) {
        cx.update(rustcn::init);
        let seen = Rc::new(Cell::new(None));
        let (_, cx) = cx.add_window_view(|_, _| BlueView(seen.clone()));
        cx.run_until_parked();
        assert_eq!(seen.get(), Some(rgb(0x1447e6).into()));
        cx.update(|_, cx| assert_eq!(cx.theme().primary, Theme::light().primary));
    }

    #[test]
    fn blue_theme_changes_only_the_primary_chart_and_sidebar_primary_colors() {
        let light = Theme::light();
        let blue = blue_theme(&light);
        assert_eq!(blue.primary, rgb(0x1447e6).into());
        assert_eq!(blue.sidebar_primary, rgb(0x155dfc).into());
        assert_eq!(
            blue_theme(&Theme::dark()).sidebar_primary,
            rgb(0x2b7fff).into()
        );
        assert_eq!(blue.background, light.background);
        assert_eq!(blue.mode(), light.mode());
        assert_eq!(blue.border, light.border);
        assert_eq!(blue.muted, light.muted);
    }
}
