use std::collections::HashSet;

use gpui::{
    AnyElement, Context, Entity, IntoElement, Render, SharedString, Window, div, prelude::*, px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

struct Node {
    name: &'static str,
    items: Option<&'static [Node]>,
}

const fn file(name: &'static str) -> Node {
    Node { name, items: None }
}

const fn folder(name: &'static str, items: &'static [Node]) -> Node {
    Node {
        name,
        items: Some(items),
    }
}

const FILE_TREE: &[Node] = &[
    folder(
        "components",
        &[
            folder(
                "ui",
                &[
                    file("button.tsx"),
                    file("card.tsx"),
                    file("dialog.tsx"),
                    file("input.tsx"),
                    file("select.tsx"),
                    file("table.tsx"),
                ],
            ),
            file("login-form.tsx"),
            file("register-form.tsx"),
        ],
    ),
    folder("lib", &[file("utils.ts"), file("cn.ts"), file("api.ts")]),
    folder(
        "hooks",
        &[
            file("use-media-query.ts"),
            file("use-debounce.ts"),
            file("use-local-storage.ts"),
        ],
    ),
    folder("types", &[file("index.d.ts"), file("api.d.ts")]),
    folder(
        "public",
        &[file("favicon.ico"), file("logo.svg"), file("images")],
    ),
    file("app.tsx"),
    file("layout.tsx"),
    file("globals.css"),
    file("package.json"),
    file("tsconfig.json"),
    file("README.md"),
    file(".gitignore"),
];

pub struct CollapsibleFileTree {
    open: HashSet<&'static str>,
    tab: SharedString,
}

impl CollapsibleFileTree {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            open: HashSet::new(),
            tab: "explorer".into(),
        }
    }

    fn render_item(&self, node: &'static Node, cx: &mut Context<Self>) -> AnyElement {
        match node.items {
            Some(items) => self.render_folder(node.name, items, cx),
            None => render_file(node.name, cx),
        }
    }

    fn render_folder(
        &self,
        name: &'static str,
        items: &'static [Node],
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let open = self.open.contains(name);
        let entity = cx.entity();
        let children: Vec<AnyElement> = items
            .iter()
            .map(|item| self.render_item(item, cx))
            .collect();
        let chevron = if open {
            IconName::ChevronDown
        } else {
            IconName::ChevronRight
        };
        markup! {
            <Collapsible>
                <CollapsibleTrigger
                    id={SharedString::from(format!("folder-{name}"))}
                    w_full
                    open={open}
                    on_open_change={move |open, _, cx| entity.update(cx, |this, cx| {
                        if open {
                            this.open.insert(name);
                        } else {
                            this.open.remove(name);
                        }
                        cx.notify();
                    })}
                >
                    <Button
                        id={SharedString::from(format!("folder-button-{name}"))}
                        variant={ButtonVariant::Ghost}
                        size={ButtonSize::Small}
                        w_full
                        justify_start
                        expanded={open}
                    >
                        {Icon::new(chevron).size_3p5()}
                        {Icon::new(IconName::Folder).size_3p5()}
                        {name}
                    </Button>
                </CollapsibleTrigger>
                <CollapsibleContent open={open} mt_1 ml_5>
                    <div flex flex_col gap_1>
                        {..children}
                    </div>
                </CollapsibleContent>
            </Collapsible>
        }
        .into_any_element()
    }
}

fn render_file(name: &'static str, cx: &Context<CollapsibleFileTree>) -> AnyElement {
    markup! {
        <Button
            id={SharedString::from(format!("file-{name}"))}
            variant={ButtonVariant::Link}
            size={ButtonSize::Small}
            w_full
            justify_start
            gap_2
            text_color={cx.theme().foreground}
        >
            {Icon::new(IconName::File).size_3p5()}
            {name}
        </Button>
    }
    .into_any_element()
}

fn tabs(tab: SharedString, entity: Entity<CollapsibleFileTree>) -> impl IntoElement {
    markup! {
        <Tabs
            value={tab}
            on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                this.tab = value;
                cx.notify();
            })}
        >
            <TabsList w_full>
                <TabsTrigger value="explorer">"Explorer"</TabsTrigger>
                <TabsTrigger value="settings">"Outline"</TabsTrigger>
            </TabsList>
        </Tabs>
    }
}

impl Render for CollapsibleFileTree {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let items: Vec<AnyElement> = FILE_TREE
            .iter()
            .map(|item| self.render_item(item, cx))
            .collect();
        markup! {
            <Card size={CardSize::Small} w={px(256.)} gap_2>
                <CardContent>
                    {tabs(self.tab.clone(), cx.entity())}
                </CardContent>
                <CardContent>
                    <div flex flex_col gap_1>
                        {..items}
                    </div>
                </CardContent>
            </Card>
        }
    }
}
