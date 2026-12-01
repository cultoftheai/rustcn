use gpui::{App, IntoElement, div, img, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

struct Model {
    name: &'static str,
    description: &'static str,
    image: &'static str,
}

const MODELS: [Model; 3] = [
    Model {
        name: "v0-1.5-sm",
        description: "Everyday tasks and UI generation.",
        image: "images/photo-1650804068570.jpg",
    },
    Model {
        name: "v0-1.5-lg",
        description: "Advanced thinking or reasoning.",
        image: "images/photo-1610280777472.jpg",
    },
    Model {
        name: "v0-2.0-mini",
        description: "Open Source model for everyone.",
        image: "images/photo-1602146057681.jpg",
    },
];

pub fn item_header(cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    markup! {
        <div flex w_full max_w={px(576.)} flex_col gap_6>
            <ItemGroup grid grid_cols={3} gap_4>
                for model in MODELS.iter() {
                    <Item variant={ItemVariant::Outline}>
                        <ItemHeader>
                            {img(cover_image(model.image, 1.)).size(px(148.)).rounded(theme.radius_sm)}
                        </ItemHeader>
                        <ItemContent>
                            <ItemTitle>{model.name}</ItemTitle>
                            <ItemDescription>{model.description}</ItemDescription>
                        </ItemContent>
                    </Item>
                }
            </ItemGroup>
        </div>
    }
}
