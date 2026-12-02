use gpui::{App, Context, Entity, IntoElement, Render, SharedString, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const PROVIDERS: [(&str, [(&str, &str); 2]); 2] = [
    ("OpenAI", [("gpt-5", "GPT-5"), ("gpt-5-mini", "GPT-5 mini")]),
    (
        "Anthropic",
        [
            ("claude-sonnet-4-5", "Claude Sonnet 4.5"),
            ("claude-haiku-4-5", "Claude Haiku 4.5"),
        ],
    ),
];

const EFFORTS: [(&str, &str); 3] = [("low", "Low"), ("medium", "Medium"), ("high", "High")];

pub struct ModelSelectorDemo {
    text: Entity<TextareaState>,
    model: SharedString,
    effort: SharedString,
    model_open: bool,
    effort_open: bool,
}

impl ModelSelectorDemo {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        let text = cx.new(TextareaState::new);
        cx.subscribe(&text, |this, _, event: &TextareaEvent, cx| match event {
            TextareaEvent::Change => cx.notify(),
            TextareaEvent::Submit => this.send(cx),
        })
        .detach();
        Self {
            text,
            model: "gpt-5".into(),
            effort: "medium".into(),
            model_open: false,
            effort_open: false,
        }
    }

    fn send(&mut self, cx: &mut Context<Self>) {
        if self.text.read(cx).text().trim().is_empty() {
            return;
        }
        self.text.update(cx, |state, cx| state.set_text("", cx));
        cx.notify();
    }

    fn set<T: 'static>(
        view: &Entity<Self>,
        apply: fn(&mut Self, T),
    ) -> impl Fn(T, &mut Window, &mut App) + 'static {
        let view = view.clone();
        move |value, _, cx| {
            view.update(cx, |this, cx| {
                apply(this, value);
                cx.notify();
            })
        }
    }

    fn model_menu(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <DropdownMenu
                open={self.model_open}
                on_open_change={Self::set(&view, |this, open| this.model_open = open)}
                trigger=<InputGroupButton
                    size={InputGroupButtonSize::Small}
                    variant={ButtonVariant::Outline}
                    expanded={self.model_open}
                >
                    {model_name(&self.model)}
                    {Icon::new(IconName::ChevronDown)}
                </InputGroupButton>
            >
                <DropdownMenuContent align={DropdownMenuAlign::Start} w={px(192.)}>
                    for (ix, (provider, models)) in PROVIDERS.iter().enumerate() {
                        if ix > 0 {
                            <DropdownMenuSeparator />
                        }
                        <DropdownMenuGroup>
                            <DropdownMenuLabel>{*provider}</DropdownMenuLabel>
                            <DropdownMenuRadioGroup
                                value={self.model.clone()}
                                on_change={Self::set(&view, |this, model| this.model = model)}
                            >
                                for (jx, (id, name)) in models.iter().enumerate() {
                                    <DropdownMenuRadioItem
                                        id={("model", ix * 2 + jx)}
                                        value={*id}
                                        close_on_click={true}
                                    >
                                        {*name}
                                    </DropdownMenuRadioItem>
                                }
                            </DropdownMenuRadioGroup>
                        </DropdownMenuGroup>
                    }
                </DropdownMenuContent>
            </DropdownMenu>
        }
    }

    fn effort_menu(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <DropdownMenu
                open={self.effort_open}
                on_open_change={Self::set(&view, |this, open| this.effort_open = open)}
                trigger=<InputGroupButton
                    size={InputGroupButtonSize::Small}
                    variant={ButtonVariant::Outline}
                    expanded={self.effort_open}
                >
                    <div text_color={cx.theme().muted_foreground}>"Effort"</div>
                    {effort_name(&self.effort)}
                    {Icon::new(IconName::ChevronDown)}
                </InputGroupButton>
            >
                <DropdownMenuContent align={DropdownMenuAlign::Start} w={px(144.)}>
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"Effort"</DropdownMenuLabel>
                        <DropdownMenuRadioGroup
                            value={self.effort.clone()}
                            on_change={Self::set(&view, |this, effort| this.effort = effort)}
                        >
                            for (ix, (id, name)) in EFFORTS.iter().enumerate() {
                                <DropdownMenuRadioItem
                                    id={("effort", ix)}
                                    value={*id}
                                    close_on_click={true}
                                >
                                    {*name}
                                </DropdownMenuRadioItem>
                            }
                        </DropdownMenuRadioGroup>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        }
    }
}

impl Render for ModelSelectorDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let can_send = !self.text.read(cx).text().trim().is_empty();
        markup! {
            <div w_full max_w={px(512.)} py_6>
                <InputGroup>
                    <InputGroupTextarea
                        state={&self.text}
                        submit_on_enter={true}
                        placeholder="Ask the agent to change your code..."
                        p_3
                    />
                    <InputGroupAddon align={InputGroupAddonAlign::BlockEnd}>
                        <InputGroupButton
                            size={InputGroupButtonSize::IconSmall}
                            variant={ButtonVariant::Outline}
                            rounded_full
                            disabled={can_send}
                        >
                            {Icon::new(IconName::Plus)}
                        </InputGroupButton>
                        <div flex_1 flex justify_end>{self.model_menu(cx)}</div>
                        {self.effort_menu(cx)}
                        <InputGroupButton
                            size={InputGroupButtonSize::IconSmall}
                            variant={ButtonVariant::Primary}
                            rounded_full
                            disabled={!can_send}
                            on_click={cx.listener(|this, _, _, cx| this.send(cx))}
                        >
                            {Icon::new(IconName::ArrowUp)}
                        </InputGroupButton>
                    </InputGroupAddon>
                </InputGroup>
            </div>
        }
    }
}

fn model_name(model: &str) -> &'static str {
    PROVIDERS
        .iter()
        .flat_map(|(_, models)| models)
        .find(|(id, _)| *id == model)
        .map_or(PROVIDERS[0].1[0].1, |(_, name)| name)
}

fn effort_name(effort: &str) -> &'static str {
    EFFORTS
        .iter()
        .find(|(id, _)| *id == effort)
        .map_or(EFFORTS[1].1, |(_, name)| name)
}
