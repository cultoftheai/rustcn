use gpui::{App, IntoElement, div, img, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

struct Song {
    title: &'static str,
    artist: &'static str,
    album: &'static str,
    duration: &'static str,
    image: &'static str,
}

const MUSIC: [Song; 3] = [
    Song {
        title: "Midnight City Lights",
        artist: "Neon Dreams",
        album: "Electric Nights",
        duration: "3:45",
        image: "images/midnight-city-lights.png",
    },
    Song {
        title: "Coffee Shop Conversations",
        artist: "The Morning Brew",
        album: "Urban Stories",
        duration: "4:05",
        image: "images/coffee-shop-conversations.png",
    },
    Song {
        title: "Digital Rain",
        artist: "Cyber Symphony",
        album: "Binary Beats",
        duration: "3:30",
        image: "images/digital-rain.png",
    },
];

pub fn item_image(cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    markup! {
        <div flex w_full max_w={px(448.)} flex_col gap_6>
            <ItemGroup gap_4>
                for (ix, song) in MUSIC.iter().enumerate() {
                    <Item id={("item_image", ix)} variant={ItemVariant::Outline}>
                        <ItemMedia variant={ItemMediaVariant::Image}>
                            {img(song.image).size_full().rounded(theme.radius_sm).grayscale(true)}
                        </ItemMedia>
                        <ItemContent>
                            <ItemTitle gap_1>
                                {format!("{} -", song.title)}
                                <div text_color={theme.muted_foreground}>{song.album}</div>
                            </ItemTitle>
                            <ItemDescription>{song.artist}</ItemDescription>
                        </ItemContent>
                        <ItemContent flex_none text_center>
                            <ItemDescription>{song.duration}</ItemDescription>
                        </ItemContent>
                    </Item>
                }
            </ItemGroup>
        </div>
    }
}
