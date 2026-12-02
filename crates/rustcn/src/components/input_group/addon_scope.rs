//! How an [`InputGroupAddon`](super::InputGroupAddon) learns which children it holds: an
//! addon that holds an `InputGroupButton` or a `Kbd`, at any depth, moves toward the group
//! border.

use std::panic::Location;

use gpui::{
    AnyElement, App, Bounds, Display, Element, ElementId, Global, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, Pixels, Style, Window, px, relative,
};

use super::InputGroupAddonAlign;

/// A child kind that moves its addon toward the group border.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AddonChild {
    Button,
    Kbd,
}

/// The child kinds found inside one addon.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct AddonChildren {
    button: bool,
    kbd: bool,
}

/// The children of the addon that is laying out, or None outside an addon.
#[derive(Default)]
struct OpenAddon(Option<AddonChildren>);

impl Global for OpenAddon {}

/// Marks `child` in the addon that is laying out and returns true; returns false outside an
/// addon.
pub(crate) fn report(cx: &mut App, child: AddonChild) -> bool {
    let Some(Some(children)) = cx.try_global::<OpenAddon>().map(|open| open.0) else {
        return false;
    };
    let children = match child {
        AddonChild::Button => AddonChildren {
            button: true,
            ..children
        },
        AddonChild::Kbd => AddonChildren {
            kbd: true,
            ..children
        },
    };
    cx.set_global(OpenAddon(Some(children)));
    true
}

/// The left and right margin of an addon: -4.8px toward the border next to a button, -2.4px
/// next to a Kbd, none for block addons.
fn margin(align: InputGroupAddonAlign, children: AddonChildren) -> (Pixels, Pixels) {
    let shift = if children.button {
        px(-4.8)
    } else if children.kbd {
        px(-2.4)
    } else {
        px(0.)
    };
    match align {
        InputGroupAddonAlign::InlineStart => (shift, px(0.)),
        InputGroupAddonAlign::InlineEnd => (px(0.), shift),
        InputGroupAddonAlign::BlockStart | InputGroupAddonAlign::BlockEnd => (px(0.), px(0.)),
    }
}

/// The layout node around an addon: its margin, and the full width of a block addon.
fn style(align: InputGroupAddonAlign, children: AddonChildren) -> Style {
    let (left, right) = margin(align, children);
    let mut style = Style {
        display: Display::Flex,
        ..Style::default()
    };
    style.margin.left = left.into();
    style.margin.right = right.into();
    match align {
        InputGroupAddonAlign::InlineStart | InputGroupAddonAlign::InlineEnd => {
            style.flex_shrink = 0.;
        }
        InputGroupAddonAlign::BlockStart | InputGroupAddonAlign::BlockEnd => {
            style.size.width = relative(1.).into();
        }
    }
    style
}

/// Wraps the div of one addon. `request_layout` opens [`OpenAddon`], lays the div out (which
/// renders its children, which report themselves), restores the global, then adds a layout
/// node with the margin those children call for.
pub(crate) struct AddonBox {
    align: InputGroupAddonAlign,
    child: AnyElement,
}

impl AddonBox {
    pub(crate) fn new(align: InputGroupAddonAlign, child: AnyElement) -> Self {
        Self { align, child }
    }
}

impl IntoElement for AddonBox {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for AddonBox {
    type RequestLayoutState = ();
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
    ) -> (LayoutId, ()) {
        let saved = cx.try_global::<OpenAddon>().and_then(|open| open.0);
        cx.set_global(OpenAddon(Some(AddonChildren::default())));
        let child = self.child.request_layout(window, cx);
        let children = cx.global::<OpenAddon>().0.unwrap_or_default();
        cx.set_global(OpenAddon(saved));
        let layout_id = window.request_layout(style(self.align, children), [child], cx);
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;

    #[test]
    fn margin_follows_align_and_children() {
        let none = AddonChildren::default();
        let button = AddonChildren {
            button: true,
            kbd: false,
        };
        let kbd = AddonChildren {
            button: false,
            kbd: true,
        };
        let both = AddonChildren {
            button: true,
            kbd: true,
        };
        let (zero, b, k) = (px(0.), px(-4.8), px(-2.4));
        let cases = [
            (InputGroupAddonAlign::InlineStart, none, (zero, zero)),
            (InputGroupAddonAlign::InlineStart, button, (b, zero)),
            (InputGroupAddonAlign::InlineStart, kbd, (k, zero)),
            (InputGroupAddonAlign::InlineStart, both, (b, zero)),
            (InputGroupAddonAlign::InlineEnd, button, (zero, b)),
            (InputGroupAddonAlign::InlineEnd, kbd, (zero, k)),
            (InputGroupAddonAlign::BlockStart, button, (zero, zero)),
            (InputGroupAddonAlign::BlockEnd, kbd, (zero, zero)),
        ];
        for (align, children, expected) in cases {
            assert_eq!(margin(align, children), expected, "{align:?} {children:?}");
        }
    }

    #[gpui::test]
    fn report_marks_only_an_open_addon(cx: &mut TestAppContext) {
        cx.update(|cx| {
            assert!(!report(cx, AddonChild::Button));
            cx.set_global(OpenAddon(None));
            assert!(!report(cx, AddonChild::Kbd));
            cx.set_global(OpenAddon(Some(AddonChildren::default())));
            assert!(report(cx, AddonChild::Kbd));
            assert_eq!(
                cx.global::<OpenAddon>().0,
                Some(AddonChildren {
                    button: false,
                    kbd: true
                })
            );
        });
    }
}
