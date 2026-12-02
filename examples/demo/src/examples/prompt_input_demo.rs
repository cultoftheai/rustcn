use std::path::PathBuf;

use gpui::{
    Context, Entity, IntoElement, PathPromptOptions, Render, SharedString, Subscription, Window,
    div, prelude::*, px,
};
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

pub struct PromptInputDemo {
    text: Entity<TextareaState>,
    files: Vec<(usize, SharedString)>,
    next_file_id: usize,
    model: SharedString,
    effort: SharedString,
    model_open: bool,
    effort_open: bool,
    _subscription: Subscription,
}

impl PromptInputDemo {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        let text = cx.new(TextareaState::new);
        let subscription = cx.subscribe(&text, |this, _, event, cx| match event {
            TextareaEvent::Change => cx.notify(),
            TextareaEvent::Submit => this.submit(cx),
        });
        Self {
            text,
            files: Vec::new(),
            next_file_id: 0,
            model: "gpt-5".into(),
            effort: "medium".into(),
            model_open: false,
            effort_open: false,
            _subscription: subscription,
        }
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        if self.text.read(cx).text().trim().is_empty() {
            return;
        }
        self.text.update(cx, |state, cx| state.set_text("", cx));
        self.files.clear();
        cx.notify();
    }

    fn attach(&mut self, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = paths.await {
                this.update(cx, |this, cx| this.add_files(paths, cx)).ok();
            }
        })
        .detach();
    }

    fn add_files(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        for name in paths.iter().filter_map(|path| path.file_name()) {
            let name = SharedString::from(name.to_string_lossy().into_owned());
            self.files.push((self.next_file_id, name));
            self.next_file_id += 1;
        }
        cx.notify();
    }

    fn remove_file(&mut self, id: usize, cx: &mut Context<Self>) {
        self.files.retain(|(file_id, _)| *file_id != id);
        cx.notify();
    }

    fn attachments(&self, cx: &mut Context<Self>) -> InputGroupAddon {
        markup! {
            <InputGroupAddon align={InputGroupAddonAlign::BlockStart} flex_wrap>
                for (id, name) in self.files.iter().cloned() {
                    <Attachment
                        id={("prompt_input_attachment", id)}
                        size={AttachmentSize::Small}
                        media={AttachmentMedia::Icon(IconName::FileText)}
                        title={name}
                    >
                        <AttachmentAction
                            id={("prompt_input_remove", id)}
                            icon={IconName::X}
                            on_click={cx.listener(move |this, _, _, cx| this.remove_file(id, cx))}
                        />
                    </Attachment>
                }
            </InputGroupAddon>
        }
    }

    fn model_menu(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let name = PROVIDERS
            .iter()
            .flat_map(|(_, models)| models)
            .find(|(id, _)| self.model == *id)
            .map_or("", |(_, name)| name);
        markup! {
            <DropdownMenu
                open={self.model_open}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.model_open = open;
                    cx.notify();
                })}
                trigger=<InputGroupButton
                    size={InputGroupButtonSize::Small}
                    variant={ButtonVariant::Outline}
                    expanded={self.model_open}
                >
                    {name}
                    {Icon::new(IconName::ChevronDown)}
                </InputGroupButton>
            >
                <DropdownMenuContent w={px(192.)}>
                    for (index, (provider, models)) in PROVIDERS.iter().enumerate() {
                        if index > 0 {
                            <DropdownMenuSeparator />
                        }
                        {self.model_group(provider, models, index * models.len(), cx)}
                    }
                </DropdownMenuContent>
            </DropdownMenu>
        }
    }

    fn model_group(
        &self,
        provider: &'static str,
        models: &[(&'static str, &'static str)],
        first: usize,
        cx: &mut Context<Self>,
    ) -> DropdownMenuGroup {
        let view = cx.entity();
        markup! {
            <DropdownMenuGroup>
                <DropdownMenuLabel>{provider}</DropdownMenuLabel>
                <DropdownMenuRadioGroup
                    value={self.model.clone()}
                    on_change={move |value, _, cx| view.update(cx, |this, cx| {
                        this.model = value;
                        cx.notify();
                    })}
                >
                    for (ix, (id, name)) in models.iter().enumerate() {
                        <DropdownMenuRadioItem
                            id={("prompt_input_model", first + ix)}
                            value={*id}
                            close_on_click={true}
                        >
                            {*name}
                        </DropdownMenuRadioItem>
                    }
                </DropdownMenuRadioGroup>
            </DropdownMenuGroup>
        }
    }

    fn effort_menu(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let (open_view, value_view) = (cx.entity(), cx.entity());
        let name = EFFORTS
            .iter()
            .find(|(id, _)| self.effort == *id)
            .map_or("", |(_, name)| name);
        markup! {
            <DropdownMenu
                open={self.effort_open}
                on_open_change={move |open, _, cx| open_view.update(cx, |this, cx| {
                    this.effort_open = open;
                    cx.notify();
                })}
                trigger=<InputGroupButton
                    size={InputGroupButtonSize::Small}
                    variant={ButtonVariant::Outline}
                    expanded={self.effort_open}
                >
                    <div text_color={cx.theme().muted_foreground}>"Effort"</div>
                    {name}
                    {Icon::new(IconName::ChevronDown)}
                </InputGroupButton>
            >
                <DropdownMenuContent w={px(144.)}>
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"Effort"</DropdownMenuLabel>
                        <DropdownMenuRadioGroup
                            value={self.effort.clone()}
                            on_change={move |value, _, cx| value_view.update(cx, |this, cx| {
                                this.effort = value;
                                cx.notify();
                            })}
                        >
                            for (ix, (id, name)) in EFFORTS.iter().enumerate() {
                                <DropdownMenuRadioItem
                                    id={("prompt_input_effort", ix)}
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

impl Render for PromptInputDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let can_send = !self.text.read(cx).text().trim().is_empty();
        markup! {
            <div w_full max_w={px(512.)} py_6>
                <InputGroup>
                    if !self.files.is_empty() {
                        {self.attachments(cx)}
                    }
                    <InputGroupTextarea
                        state={&self.text}
                        placeholder="Ask the agent to change your code..."
                        submit_on_enter={true}
                        p_3
                    />
                    <InputGroupAddon align={InputGroupAddonAlign::BlockEnd}>
                        <InputGroupButton
                            size={InputGroupButtonSize::IconSmall}
                            variant={ButtonVariant::Outline}
                            rounded_full
                            on_click={cx.listener(|this, _, _, cx| this.attach(cx))}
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
                            on_click={cx.listener(|this, _, _, cx| this.submit(cx))}
                        >
                            {Icon::new(IconName::ArrowUp)}
                        </InputGroupButton>
                    </InputGroupAddon>
                </InputGroup>
            </div>
        }
    }
}
