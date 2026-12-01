use gpui::{App, Context, Entity, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct ContextMenuSides {
    open: [bool; 4],
}

impl ContextMenuSides {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: [false; 4] }
    }

    fn set_open(view: &Entity<Self>, ix: usize) -> impl Fn(bool, &mut Window, &mut App) + 'static {
        let view = view.clone();
        move |open, _, cx| {
            view.update(cx, |this, cx| {
                this.open[ix] = open;
                cx.notify();
            })
        }
    }
}

impl Render for ContextMenuSides {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let view = cx.entity();
        let sides = [
            (ContextMenuSide::Top, "top"),
            (ContextMenuSide::Right, "right"),
            (ContextMenuSide::Bottom, "bottom"),
            (ContextMenuSide::Left, "left"),
        ];
        markup! {
            <div grid grid_cols={2} gap_4 w={px(384.)}>
                for (ix, (side, name)) in sides.into_iter().enumerate() {
                    <ContextMenu
                        id={("context-menu", ix)}
                        open={self.open[ix]}
                        on_open_change={Self::set_open(&view, ix)}
                        trigger=<div flex w={px(184.)} h={px(103.5)} items_center justify_center rounded={theme.radius_xl} border_1 border_dashed border_color={theme.border} text_size={theme.text_sm}>{format!("Right click ({name})")}</div>
                    >
                        <ContextMenuContent side={side}>
                            <ContextMenuGroup>
                                <ContextMenuItem>"Back"</ContextMenuItem>
                                <ContextMenuItem>"Forward"</ContextMenuItem>
                                <ContextMenuItem>"Reload"</ContextMenuItem>
                            </ContextMenuGroup>
                        </ContextMenuContent>
                    </ContextMenu>
                }
            </div>
        }
    }
}
