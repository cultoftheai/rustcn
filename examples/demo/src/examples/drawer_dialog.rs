use gpui::{App, Context, Div, Entity, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct DrawerDialog {
    open: bool,
    email: Entity<InputState>,
    username: Entity<InputState>,
}

impl DrawerDialog {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            open: false,
            email: input(cx, "shadcn@example.com"),
            username: input(cx, "@shadcn"),
        }
    }
}

fn input(cx: &mut Context<DrawerDialog>, text: &'static str) -> Entity<InputState> {
    cx.new(|cx| {
        let mut state = InputState::new(cx);
        state.set_text(text, cx);
        state
    })
}

fn profile_form(email: &Entity<InputState>, username: &Entity<InputState>) -> Div {
    markup! {
        <div flex flex_col gap_6>
            <div flex flex_col gap_3>
                <Label>"Email"</Label>
                <Input state={email} />
            </div>
            <div flex flex_col gap_3>
                <Label>"Username"</Label>
                <Input state={username} />
            </div>
            <Button>"Save changes"</Button>
        </div>
    }
}

impl Render for DrawerDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let desktop = window.viewport_size().width >= px(768.);
        let on_close = move |_: &mut Window, cx: &mut App| {
            view.update(cx, |this, cx| {
                this.open = false;
                cx.notify();
            })
        };
        markup! {
            <div>
                <Button
                    variant={ButtonVariant::Outline}
                    on:click={cx.listener(|this, _, _, cx| {
                        this.open = true;
                        cx.notify();
                    })}
                >
                    "Edit Profile"
                </Button>
                if desktop {
                    <Dialog
                        open={self.open}
                        w={px(425.)}
                        title="Edit profile"
                        description="Make changes to your profile here. Click save when you're done."
                        on_close={on_close}
                    >
                        {profile_form(&self.email, &self.username)}
                    </Dialog>
                } else {
                    <Drawer
                        open={self.open}
                        title=<div text_left>"Edit profile"</div>
                        description=<div text_left>
                            "Make changes to your profile here. Click save when you're done."
                        </div>
                        on_close={on_close}
                    >
                        {profile_form(&self.email, &self.username).p_4()}
                    </Drawer>
                }
            </div>
        }
    }
}
