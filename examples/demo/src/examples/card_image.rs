use gpui::{App, IntoElement, black, div, img, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn card_image(cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    let brightness = if theme.mode() == ThemeMode::Dark {
        0.6
    } else {
        0.4
    };
    markup! {
        <Card relative w={px(384.)} pt_0>
            <div relative w_full h={px(216.)}>
                {img(cover_image("images/shadcn1.png", 16. / 9.)).size_full().rounded_t(theme.radius_xl).grayscale(true)}
                <div absolute inset_0 rounded_t={theme.radius_xl} bg={black().opacity(brightness)} />
                <div absolute inset_0 rounded_t={theme.radius_xl} bg={black().opacity(0.35)} />
            </div>
            <CardHeader>
                <CardAction>
                    <Badge variant={BadgeVariant::Secondary}>"Featured"</Badge>
                </CardAction>
                <CardTitle>"Design systems meetup"</CardTitle>
                <CardDescription>
                    "A practical talk on component APIs, accessibility, and shipping faster."
                </CardDescription>
            </CardHeader>
            <CardFooter>
                <Button w_full>"View Event"</Button>
            </CardFooter>
        </Card>
    }
}
