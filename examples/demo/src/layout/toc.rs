//! The right column: "On This Page", the headings of the open page.

use gpui::{Context, Div, FontWeight, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use crate::docs::Docs;

const TOC_WIDTH: f32 = 288.;

impl Docs {
    pub(crate) fn render_toc(&self, cx: &Context<Self>) -> Div {
        let theme = cx.theme();
        let active = self.active_heading();
        let foreground = theme.foreground;
        markup! {
            <div flex flex_col flex_none gap_2 w={px(TOC_WIDTH)} h_full px_8 pt_12>
                <div h_6 text_xs font_weight={FontWeight::MEDIUM} text_color={theme.muted_foreground}>
                    "On This Page"
                </div>
                for (ix, title) in self.page().headings() {
                    <div
                        id={("toc", ix)}
                        text_size={px(12.8)}
                        cursor_pointer
                        text_color={if Some(ix) == active { foreground } else { theme.muted_foreground }}
                        font_weight={if Some(ix) == active { FontWeight::MEDIUM } else { FontWeight::NORMAL }}
                        hover={move |style| style.text_color(foreground)}
                        on_click={cx.listener(move |this, _, _, cx| this.scroll_to_block(ix, cx))}
                    >
                        {title}
                    </div>
                }
            </div>
        }
    }

    /// The block index of the active heading: the one last selected, or else the one the
    /// page is scrolled to.
    pub(crate) fn active_heading(&self) -> Option<usize> {
        self.selected_heading.or_else(|| self.scrolled_heading())
    }

    /// The last heading scrolled to the top of the content, or the last heading of the page
    /// once it is scrolled to its end.
    fn scrolled_heading(&self) -> Option<usize> {
        let headings = self.page().headings().map(|(ix, _)| ix);
        if self.scrolled_to_end() {
            return headings.last();
        }
        let top_item = self.scroll.top_item();
        headings.take_while(|ix| *ix < top_item).last()
    }

    fn scrolled_to_end(&self) -> bool {
        let max = self.scroll.max_offset().height;
        max > px(0.) && self.scroll.offset().y <= -max + px(0.5)
    }
}
