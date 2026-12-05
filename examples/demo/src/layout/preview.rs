//! A live example above its source code, like `<ComponentPreview>` in the shadcn docs.

use gpui::{
    AnyElement, Context, Div, IntoElement, ScrollHandle, Window, div, linear_color_stop,
    linear_gradient, prelude::*, px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use super::code::{code_background, code_text, contain_scroll, copy_button, scrolling_code};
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
            Some(scroll) => full_source(ix, example, scroll, cx.theme()),
            None => self.render_source_preview(ix, example, cx),
        };
        markup! {
            <div flex flex_col overflow_hidden rounded_2xl border_1 border_color={border}>
                <div flex items_center justify_center w_full min_h={px(PREVIEW_HEIGHT)} p_10>
                    {preview}
                </div>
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
                {code_text(first_lines, cx.theme())}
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
fn full_source(ix: usize, example: &Example, scroll: &ScrollHandle, theme: &Theme) -> Div {
    let source = example.source.trim_end();
    let scroller = div()
        .id(("source", ix))
        .max_h(px(PREVIEW_HEIGHT))
        .overflow_scroll()
        .track_scroll(scroll);
    let scroller = scrolling_code(scroller, source, theme);
    markup! {
        <div relative>
            {contain_scroll(scroller, Some(scroll.clone()))}
            {copy_button(ix, source.into(), code_background(theme))}
        </div>
    }
}
