use gpui::{AnyElement, Context, IntoElement, Render, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

struct Todo {
    title: &'static str,
    description: Option<&'static str>,
    done: bool,
}

const TODOS: [Todo; 5] = [
    Todo {
        title: "Write the migration guide",
        description: Some("Cover the renamed props and the new data attributes."),
        done: true,
    },
    Todo {
        title: "Add a changeset",
        description: None,
        done: true,
    },
    Todo {
        title: "Fix the focus ring on the select trigger",
        description: Some("It is clipped by overflow-hidden on the field."),
        done: false,
    },
    Todo {
        title: "Update the registry snapshots",
        description: None,
        done: false,
    },
    Todo {
        title: "Add tests for the combobox",
        description: Some("Typing, clearing and keyboard selection."),
        done: false,
    },
];

pub struct QueueDescriptions {
    to_do_open: bool,
    completed_open: bool,
    todo_open: [bool; 5],
}

impl QueueDescriptions {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            to_do_open: true,
            completed_open: false,
            todo_open: [false; 5],
        }
    }

    fn todo_rows(&self, done: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        (0..TODOS.len())
            .filter(|&ix| TODOS[ix].done == done)
            .map(|ix| self.todo_row(ix, cx))
            .collect()
    }

    fn todo_row(&self, ix: usize, cx: &mut Context<Self>) -> AnyElement {
        let todo = &TODOS[ix];
        let line = markup! {
            <TraceLine id={("todo", ix)}>
                <TraceIcon>
                    {Icon::new(if todo.done { IconName::CircleCheck } else { IconName::Circle })}
                </TraceIcon>
                <TraceTitle>{todo.title}</TraceTitle>
            </TraceLine>
        };
        let Some(description) = todo.description else {
            return line.into_any_element();
        };
        let view = cx.entity();
        markup! {
            <TraceCollapsible
                open={self.todo_open[ix]}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.todo_open[ix] = open;
                    cx.notify();
                })}
            >
                <TraceCollapsibleTrigger id={("todo-trigger", ix)}>{line}</TraceCollapsibleTrigger>
                <TraceCollapsibleContent>{description}</TraceCollapsibleContent>
            </TraceCollapsible>
        }
        .into_any_element()
    }
}

impl Render for QueueDescriptions {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pending = self.todo_rows(false, cx);
        let completed = self.todo_rows(true, cx);
        let to_do = cx.entity();
        let done = cx.entity();
        markup! {
            <Trace max_w={px(384.)}>
                <TraceCollapsible
                    open={self.to_do_open}
                    on_open_change={move |open, _, cx| to_do.update(cx, |this, cx| {
                        this.to_do_open = open;
                        cx.notify();
                    })}
                >
                    <TraceCollapsibleTrigger>
                        <TraceLine>
                            <TraceIcon>{Icon::new(IconName::ListTodo)}</TraceIcon>
                            <TraceTitle>{format!("{} to do", pending.len())}</TraceTitle>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <Trace>{..pending}</Trace>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
                <TraceCollapsible
                    open={self.completed_open}
                    on_open_change={move |open, _, cx| done.update(cx, |this, cx| {
                        this.completed_open = open;
                        cx.notify();
                    })}
                >
                    <TraceCollapsibleTrigger>
                        <TraceLine>
                            <TraceIcon>{Icon::new(IconName::ListChecks)}</TraceIcon>
                            <TraceTitle>{format!("{} completed", completed.len())}</TraceTitle>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <Trace>{..completed}</Trace>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
            </Trace>
        }
    }
}
