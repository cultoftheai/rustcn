use gpui::{App, IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const TERMS: [&str; 4] = [
    "These terms govern your use of the workspace, including access to shared documents, project files, and collaboration tools.",
    "You are responsible for the content you upload and for ensuring that your team has the appropriate permissions to view or edit it.",
    "We may update features or limits as the service evolves. When those changes materially affect your workflow, we will notify your workspace administrators.",
    "By continuing, you agree to keep your account credentials secure and to follow your organization's acceptable use policies.",
];

pub fn card_edge_to_edge(cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    markup! {
        <Card w={px(384.)}>
            <CardHeader>
                <CardTitle>"Terms of Service"</CardTitle>
                <CardDescription>"Review the terms before accepting the agreement."</CardDescription>
            </CardHeader>
            <CardContent mb={px(-16.)}>
                <div
                    id="terms"
                    flex
                    flex_col
                    gap_4
                    mx={px(-16.)}
                    max_h={px(192.)}
                    overflow_y_scroll
                    border_t_1
                    border_color={theme.border}
                    bg={theme.muted.opacity(0.5)}
                    px_4
                    py_4
                    text_size={theme.text_sm}
                    line_height={px(22.75)}
                >
                    for paragraph in TERMS {
                        <div>{paragraph}</div>
                    }
                </div>
            </CardContent>
            <CardFooter justify_end gap_2>
                <Button variant={ButtonVariant::Outline}>"Decline"</Button>
                <Button>"Accept"</Button>
            </CardFooter>
        </Card>
    }
}
