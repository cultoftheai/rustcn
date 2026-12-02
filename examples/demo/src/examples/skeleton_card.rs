use gpui::{IntoElement, prelude::*, px, relative};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn skeleton_card() -> impl IntoElement {
    markup! {
        <Card w={px(320.)}>
            <CardHeader>
                <CardTitle>
                    <Skeleton h_4 w={relative(2. / 3.)} />
                </CardTitle>
                <CardDescription>
                    <Skeleton h_4 w={relative(0.5)} />
                </CardDescription>
            </CardHeader>
            <CardContent>
                <Skeleton w_full h={px(162.)} />
            </CardContent>
        </Card>
    }
}
