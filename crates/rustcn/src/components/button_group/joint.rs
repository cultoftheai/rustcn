//! How a child of a [`ButtonGroup`](super::ButtonGroup) joins its neighbours: square inner
//! corners and one shared border.

use std::panic::Location;

use gpui::{
    AnyElement, App, Bounds, Corners, Element, ElementId, Global, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, Pixels, Styled, Window, px,
};

use super::ButtonGroupOrientation;
use crate::theme::Theme;

/// The shape a child of a button group takes: its four corners and whether it drops the
/// border it shares with the previous child.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Joint {
    pub(crate) corners: Corners<Pixels>,
    pub(crate) drops_leading_border: bool,
    pub(crate) orientation: ButtonGroupOrientation,
}

/// The joint of child `ix` of `count`. Outer corners: `theme.radius_lg`. Inner corners: 0.
pub(crate) fn joint(
    ix: usize,
    count: usize,
    orientation: ButtonGroupOrientation,
    theme: &Theme,
) -> Joint {
    let (first, last) = (ix == 0, ix + 1 == count);
    let round = |outer: bool| if outer { theme.radius_lg } else { px(0.) };
    let corners = match orientation {
        ButtonGroupOrientation::Horizontal => Corners {
            top_left: round(first),
            bottom_left: round(first),
            top_right: round(last),
            bottom_right: round(last),
        },
        ButtonGroupOrientation::Vertical => Corners {
            top_left: round(first),
            top_right: round(first),
            bottom_left: round(last),
            bottom_right: round(last),
        },
    };
    Joint {
        corners,
        drops_leading_border: !first,
        orientation,
    }
}

impl Joint {
    /// Sets the four corners and, after the first child, `border_l_0` (row) or `border_t_0`
    /// (column).
    pub(crate) fn apply<E: Styled>(&self, element: E) -> E {
        let element = element
            .rounded_tl(self.corners.top_left)
            .rounded_tr(self.corners.top_right)
            .rounded_bl(self.corners.bottom_left)
            .rounded_br(self.corners.bottom_right);
        match (self.drops_leading_border, self.orientation) {
            (false, _) => element,
            (true, ButtonGroupOrientation::Horizontal) => element.border_l_0(),
            (true, ButtonGroupOrientation::Vertical) => element.border_t_0(),
        }
    }
}

/// The joint of the group child that is laying out, until a part takes it.
#[derive(Default)]
struct PendingJoint(Option<Joint>);

impl Global for PendingJoint {}

/// Returns the joint of the group child that is rendering, once: a second call returns None.
pub(crate) fn take_joint(cx: &mut App) -> Option<Joint> {
    cx.try_global::<PendingJoint>()?;
    cx.global_mut::<PendingJoint>().0.take()
}

/// Wraps one child of a group. It adds no layout node: `request_layout` stores the joint in
/// [`PendingJoint`], lays the child out (which renders it), then clears the global.
pub(crate) struct Joined {
    joint: Joint,
    child: AnyElement,
}

impl Joined {
    pub(crate) fn new(joint: Joint, child: AnyElement) -> Self {
        Self { joint, child }
    }
}

impl IntoElement for Joined {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for Joined {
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
        cx.set_global(PendingJoint(Some(self.joint)));
        let layout_id = self.child.request_layout(window, cx);
        cx.set_global(PendingJoint(None));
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
    use gpui::{TestAppContext, div};

    use super::*;

    #[test]
    fn joint_rounds_only_the_outer_corners() {
        let theme = Theme::light();
        let (r, o) = (theme.radius_lg, px(0.));
        let corners = |top_left, top_right, bottom_right, bottom_left| Corners {
            top_left,
            top_right,
            bottom_right,
            bottom_left,
        };
        let cases = [
            (
                ButtonGroupOrientation::Horizontal,
                0,
                3,
                corners(r, o, o, r),
            ),
            (
                ButtonGroupOrientation::Horizontal,
                1,
                3,
                corners(o, o, o, o),
            ),
            (
                ButtonGroupOrientation::Horizontal,
                2,
                3,
                corners(o, r, r, o),
            ),
            (
                ButtonGroupOrientation::Horizontal,
                0,
                1,
                corners(r, r, r, r),
            ),
            (ButtonGroupOrientation::Vertical, 0, 3, corners(r, r, o, o)),
            (ButtonGroupOrientation::Vertical, 1, 3, corners(o, o, o, o)),
            (ButtonGroupOrientation::Vertical, 2, 3, corners(o, o, r, r)),
            (ButtonGroupOrientation::Vertical, 0, 1, corners(r, r, r, r)),
        ];
        for (orientation, ix, count, expected) in cases {
            let actual = joint(ix, count, orientation, &theme);
            assert_eq!(actual.corners, expected, "{orientation:?} {ix} of {count}");
            assert_eq!(actual.drops_leading_border, ix > 0, "{orientation:?} {ix}");
            assert_eq!(actual.orientation, orientation);
        }
    }

    #[test]
    fn apply_sets_corners_and_drops_the_leading_border() {
        let theme = Theme::light();
        let horizontal = joint(1, 3, ButtonGroupOrientation::Horizontal, &theme);
        let mut row = horizontal.apply(div().border_1());
        let radius = Some(px(0.).into());
        assert_eq!(row.style().corner_radii.top_left, radius);
        assert_eq!(row.style().corner_radii.bottom_right, radius);
        assert_eq!(row.style().border_widths.left, Some(px(0.).into()));
        assert_eq!(row.style().border_widths.top, Some(px(1.).into()));
        let vertical = joint(2, 3, ButtonGroupOrientation::Vertical, &theme);
        let mut column = vertical.apply(div().border_1());
        assert_eq!(
            column.style().corner_radii.bottom_left,
            Some(theme.radius_lg.into())
        );
        assert_eq!(column.style().border_widths.top, Some(px(0.).into()));
        assert_eq!(column.style().border_widths.left, Some(px(1.).into()));
    }

    #[gpui::test]
    fn joint_is_taken_once(cx: &mut TestAppContext) {
        let theme = Theme::light();
        let pending = joint(0, 2, ButtonGroupOrientation::Horizontal, &theme);
        cx.update(|cx| {
            assert_eq!(take_joint(cx), None);
            cx.set_global(PendingJoint(Some(pending)));
            assert_eq!(take_joint(cx), Some(pending));
            assert_eq!(take_joint(cx), None);
        });
    }
}
