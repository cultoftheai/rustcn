//! A live example above its source code, like `<ComponentPreview>` in the shadcn docs.

use gpui::{
    AnyElement, Context, Div, IntoElement, ScrollHandle, Window, div, linear_color_stop,
    linear_gradient, prelude::*, px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use super::code::{code_background, code_text, contain_scroll, copy_button};
use crate::docs::Docs;
use crate::model::{Example, Preview};

/// Height of the preview area and of the expanded source.
const PREVIEW_HEIGHT: f32 = 288.;
/// Lines of source shown before "View Code" is clicked.
const COLLAPSED_LINES: usize = 3;

impl Docs {
    pub(crate) fn render_preview(
        &self,
        ix: usize,
        example: &Example,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let border = cx.theme().border;
        let background = code_background(cx.theme());
        let preview = self.render_example(example, window, cx);
        let source = match self.expanded.get(example.name) {
            Some(scroll) => full_source(ix, example, scroll, cx.theme().mode()),
            None => self.render_source_preview(ix, example, cx),
        };
        markup! {
            <div flex flex_col overflow_hidden rounded_2xl border_1 border_color={border}>
                {example_area().child(preview)}
                <div border_t_1 border_color={border} bg={background}>
                    {source}
                </div>
            </div>
        }
    }

    fn render_example(
        &self,
        example: &Example,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match example.preview {
            Preview::Element(render) => render(window, cx),
            Preview::View(_) => self.views[example.name].clone().into_any_element(),
        }
    }

    /// The first lines of the source, fading out under a "View Code" button.
    fn render_source_preview(&self, ix: usize, example: &Example, cx: &Context<Self>) -> Div {
        let background = code_background(cx.theme());
        let name = example.name;
        let first_lines = example
            .source
            .lines()
            .take(COLLAPSED_LINES)
            .collect::<Vec<_>>()
            .join("\n");
        let fade = linear_gradient(
            0.,
            linear_color_stop(background, 0.),
            linear_color_stop(background.opacity(0.), 1.),
        );
        markup! {
            <div relative overflow_hidden>
                {code_text(first_lines, cx.theme().mode())}
                <div absolute inset_0 flex items_center justify_center bg={fade}>
                    <Button
                        id={("view-code", ix)}
                        variant={ButtonVariant::Outline}
                        size={ButtonSize::Small}
                        rounded_lg
                        on_click={cx.listener(move |this, _, _, cx| this.expand(name, cx))}
                    >
                        "View Code"
                    </Button>
                </div>
            </div>
        }
    }
}

/// The whole source, scrollable, with a copy button.
fn full_source(ix: usize, example: &Example, scroll: &ScrollHandle, mode: ThemeMode) -> Div {
    let source = example.source.trim_end();
    let scroller = div()
        .id(("source", ix))
        .max_h(px(PREVIEW_HEIGHT))
        .overflow_scroll()
        .track_scroll(scroll)
        .child(code_text(source, mode));
    markup! {
        <div relative>
            {contain_scroll(scroller, Some(scroll.clone()))}
            {copy_button(ix, source.into())}
        </div>
    }
}

/// The area that shows a live example, centered. It is a column, so the example gets its width
/// before its height and text that wraps is measured at its final width.
fn example_area() -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .w_full()
        .min_h(px(PREVIEW_HEIGHT))
        .p_10()
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, rc::Rc};

    use gpui::{Pixels, TestAppContext};

    use super::*;

    type Heights = Rc<Cell<(Pixels, Pixels)>>;

    struct Harness(Heights);

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let (example, content) = (self.0.clone(), self.0.clone());
            let text = "Returns accepted within 30 days. Items must be unused and in original packaging. Refunds processed within 5-7 business days.";
            div().w(px(640.)).child(
                example_area()
                    .on_children_prepainted(move |bounds, _, _| {
                        example.set((bounds[0].size.height, example.get().1))
                    })
                    .child(
                        div()
                            .w_full()
                            .max_w(px(384.))
                            .flex()
                            .flex_col()
                            .on_children_prepainted(move |bounds, _, _| {
                                let sum = bounds
                                    .iter()
                                    .fold(px(0.), |sum, bounds| sum + bounds.size.height);
                                content.set((content.get().0, sum))
                            })
                            .child(div().h(px(40.)))
                            .child(div().child(text)),
                    ),
            )
        }
    }

    #[gpui::test]
    fn example_is_as_tall_as_its_wrapped_content(cx: &mut TestAppContext) {
        let heights = Heights::default();
        let probe = heights.clone();
        let (_, cx) = cx.add_window_view(|_, _| Harness(probe));
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        let (example, content) = heights.get();
        assert!(content > px(60.), "the text does not wrap: {content:?}");
        assert_eq!(example, content);
    }
}
