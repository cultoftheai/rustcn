//! A live example above its source code, like `<ComponentPreview>` in the shadcn docs.

use gpui::{
    Context, Div, IntoElement, ScrollHandle, Stateful, Window, div, linear_color_stop,
    linear_gradient, prelude::*, px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use super::code::{code_background, code_text, contain_scroll, copy_button, scrolling_code};
use super::scoped_theme::{BuildChild, ScopedTheme, blue_theme};
use crate::docs::Docs;
use crate::model::{Example, PREVIEW_HEIGHT, Preview, PreviewAlign, PreviewHeight, PreviewLayout};
/// Lines of source shown before "View Code" is clicked.
const COLLAPSED_LINES: usize = 3;

impl Docs {
    pub(crate) fn render_preview(
        &self,
        ix: usize,
        example: &Example,
        layout: PreviewLayout,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let border = cx.theme().border;
        let background = code_background(cx.theme());
        let build = self.example_builder(example);
        let preview = if layout.blue {
            ScopedTheme::new(blue_theme(cx.theme()), build).into_any_element()
        } else {
            build(window, cx)
        };
        let source = match self.expanded.get(example.name) {
            Some(scroll) => full_source(ix, example, scroll, cx.theme()),
            None => self.render_source_preview(ix, example, cx),
        };
        markup! {
            <div flex flex_col overflow_hidden rounded_2xl border_1 border_color={border}>
                {preview_area(ix, layout).child(preview)}
                <div border_t_1 border_color={border} bg={background}>
                    {source}
                </div>
            </div>
        }
    }

    fn example_builder(&self, example: &Example) -> BuildChild {
        match example.preview {
            Preview::Element(render) => Box::new(render),
            Preview::View(_) => {
                let view = self.views[example.name].clone();
                Box::new(move |_, _| view.into_any_element())
            }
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

/// Text in the preview inherits the size of the shadcn docs article (`sm:text-[15px]`).
const PREVIEW_TEXT_SIZE: f32 = 15.;

/// The area that centers the example horizontally and places it vertically. Its id keeps
/// the element state of an example apart when the page shows it more than once.
fn preview_area(ix: usize, layout: PreviewLayout) -> Stateful<Div> {
    let [top, right, bottom, left] = layout.padding.map(px);
    let area = div()
        .id(("preview", ix))
        .flex()
        .justify_center()
        .w_full()
        .pt(top)
        .pr(right)
        .pb(bottom)
        .pl(left)
        .text_size(px(PREVIEW_TEXT_SIZE));
    let area = match layout.height {
        PreviewHeight::Fit => area,
        PreviewHeight::Exact(height) => area.h(px(height)),
        PreviewHeight::AtLeast(height) => area.min_h(px(height)),
    };
    match layout.align {
        PreviewAlign::Start => area.items_start(),
        PreviewAlign::Center => area.items_center(),
        PreviewAlign::End => area.items_end(),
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
