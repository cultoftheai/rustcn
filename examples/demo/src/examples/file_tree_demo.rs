use std::collections::HashSet;

use gpui::{
    AnyElement, Context, FontWeight, IntoElement, Render, SharedString, Window, div, prelude::*,
    px, transparent_black,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

enum FileNode {
    File {
        name: &'static str,
        path: &'static str,
    },
    Folder {
        name: &'static str,
        path: &'static str,
        children: &'static [FileNode],
    },
}

const FILES: &[FileNode] = &[
    FileNode::Folder {
        name: "app",
        path: "app",
        children: &[
            FileNode::File {
                name: "layout.tsx",
                path: "app/layout.tsx",
            },
            FileNode::File {
                name: "page.tsx",
                path: "app/page.tsx",
            },
        ],
    },
    FileNode::Folder {
        name: "components",
        path: "components",
        children: &[
            FileNode::Folder {
                name: "ui",
                path: "components/ui",
                children: &[FileNode::File {
                    name: "button.tsx",
                    path: "components/ui/button.tsx",
                }],
            },
            FileNode::File {
                name: "login-form.tsx",
                path: "components/login-form.tsx",
            },
        ],
    },
];

pub struct FileTreeDemo {
    closed: HashSet<&'static str>,
    selected: &'static str,
}

impl FileTreeDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            closed: HashSet::new(),
            selected: "components/ui/button.tsx",
        }
    }

    fn render_node(&self, node: &'static FileNode, cx: &mut Context<Self>) -> AnyElement {
        match node {
            FileNode::Folder {
                name,
                path,
                children,
            } => self.render_folder(name, path, children, cx),
            FileNode::File { name, path } => self.render_file(name, path, cx),
        }
    }

    fn render_folder(
        &self,
        name: &'static str,
        path: &'static str,
        children: &'static [FileNode],
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let open = !self.closed.contains(path);
        let entity = cx.entity();
        let children: Vec<AnyElement> = children
            .iter()
            .map(|child| self.render_node(child, cx))
            .collect();
        let chevron = if open {
            IconName::ChevronDown
        } else {
            IconName::ChevronRight
        };
        markup! {
            <Collapsible>
                <CollapsibleTrigger
                    id={SharedString::from(format!("folder-{path}"))}
                    w_full
                    open={open}
                    on_open_change={move |open, _, cx| entity.update(cx, |this, cx| {
                        if open {
                            this.closed.remove(path);
                        } else {
                            this.closed.insert(path);
                        }
                        cx.notify();
                    })}
                >
                    <Button
                        id={SharedString::from(format!("folder-button-{path}"))}
                        variant={ButtonVariant::Ghost}
                        size={ButtonSize::Small}
                        w_full
                        justify_start
                        font_weight={FontWeight::NORMAL}
                    >
                        {Icon::new(chevron).size_3p5()}
                        {Icon::new(IconName::Folder).size_3p5()}
                        {name}
                    </Button>
                </CollapsibleTrigger>
                <CollapsibleContent open={open}>
                    <div ml_4 flex flex_col>
                        {..children}
                    </div>
                </CollapsibleContent>
            </Collapsible>
        }
        .into_any_element()
    }

    fn render_file(
        &self,
        name: &'static str,
        path: &'static str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let selected = self.selected == path;
        let theme = cx.theme();
        let (background, foreground) = if selected {
            (theme.accent, theme.accent_foreground)
        } else {
            (transparent_black(), theme.foreground)
        };
        let entity = cx.entity();
        markup! {
            <Button
                id={SharedString::from(format!("file-{path}"))}
                variant={ButtonVariant::Ghost}
                size={ButtonSize::Small}
                w_full
                justify_start
                font_weight={FontWeight::NORMAL}
                bg={background}
                text_color={foreground}
                on_click={move |_, _, cx| entity.update(cx, |this, cx| {
                    this.selected = path;
                    cx.notify();
                })}
            >
                {Icon::new(IconName::File).size_3p5()}
                {name}
            </Button>
        }
        .into_any_element()
    }
}

impl Render for FileTreeDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let nodes: Vec<AnyElement> = FILES
            .iter()
            .map(|node| self.render_node(node, cx))
            .collect();
        markup! {
            <div flex flex_col w_full max_w={px(320.)} py_6 text_size={cx.theme().text_sm}>
                {..nodes}
            </div>
        }
    }
}
