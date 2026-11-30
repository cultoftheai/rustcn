//! The todo list card.

use gpui::{Context, Div, Entity, SharedString, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use crate::app::Demo;

/// Which todos the list shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    All,
    Active,
    Done,
}

impl Filter {
    const ALL: [(Filter, &'static str); 3] = [
        (Filter::All, "All"),
        (Filter::Active, "Active"),
        (Filter::Done, "Done"),
    ];

    fn matches(self, todo: &Todo) -> bool {
        match self {
            Filter::All => true,
            Filter::Active => !todo.done,
            Filter::Done => todo.done,
        }
    }
}

/// One entry of the list.
#[derive(Clone, Debug, PartialEq)]
pub struct Todo {
    title: SharedString,
    done: bool,
}

/// The todo items and the active filter.
#[derive(Debug, PartialEq)]
pub struct Todos {
    items: Vec<Todo>,
    filter: Filter,
}

impl Todos {
    /// A list seeded with a few example items.
    pub fn with_examples() -> Self {
        let todo = |title: &'static str, done| Todo {
            title: title.into(),
            done,
        };
        Self {
            items: vec![
                todo("Read docs/markup-syntax.md", true),
                todo("Port a shadcn component", false),
                todo("Try the dark theme", false),
            ],
            filter: Filter::All,
        }
    }

    /// Appends a todo unless the trimmed title is empty; returns whether it was added.
    fn add(&mut self, title: &str) -> bool {
        let title = title.trim();
        if title.is_empty() {
            return false;
        }
        self.items.push(Todo {
            title: title.to_string().into(),
            done: false,
        });
        true
    }

    fn set_done(&mut self, ix: usize, done: bool) {
        self.items[ix].done = done;
    }

    fn remove(&mut self, ix: usize) {
        self.items.remove(ix);
    }

    fn clear_done(&mut self) {
        self.items.retain(|todo| !todo.done);
    }

    fn done_count(&self) -> usize {
        self.items.iter().filter(|todo| todo.done).count()
    }

    fn percent_done(&self) -> f32 {
        if self.items.is_empty() {
            return 0.;
        }
        self.done_count() as f32 * 100. / self.items.len() as f32
    }

    /// The items passing the filter, with their index in the full list.
    pub(crate) fn visible(&self) -> Vec<(usize, &Todo)> {
        self.items
            .iter()
            .enumerate()
            .filter(|(_, todo)| self.filter.matches(todo))
            .collect()
    }
}

impl Demo {
    /// The todo card: input, filters, the list and the progress bar.
    pub(crate) fn render_todos(&self, cx: &Context<Self>) -> Card {
        let todos = &self.todos;
        let theme = cx.theme();
        let visible = todos.visible();
        markup! {
            <Card flex_1 min_w={px(420.)}>
                <CardHeader>
                    <div flex items_center justify_between>
                        <CardTitle>"Todos"</CardTitle>
                        <Badge variant={BadgeVariant::Secondary}>
                            {format!("{}/{}", todos.done_count(), todos.items.len())}
                        </Badge>
                    </div>
                    <CardDescription>"Lists with for, filters with match. Press Enter to add."</CardDescription>
                </CardHeader>
                <CardContent flex flex_col gap_4>
                    <div flex gap_2>
                        <Input state={&self.todo_input} placeholder="What needs to be done?" flex_1 />
                        <Button on_click={cx.listener(|this, _, _, cx| this.add_todo_from_input(cx))}>"Add"</Button>
                    </div>
                    <div flex items_center justify_between>
                        <div flex gap_1>
                            for (ix, (filter, name)) in Filter::ALL.into_iter().enumerate() {
                                <Button
                                    id={("filter", ix)}
                                    size={ButtonSize::Small}
                                    variant={filter_variant(filter == todos.filter)}
                                    on_click={cx.listener(move |this, _, _, cx| this.set_filter(filter, cx))}
                                >
                                    {name}
                                </Button>
                            }
                        </div>
                        <Button
                            variant={ButtonVariant::Ghost}
                            size={ButtonSize::Small}
                            on_click={cx.listener(|this, _, _, cx| this.clear_done_todos(cx))}
                        >
                            "Clear done"
                        </Button>
                    </div>
                    <div flex flex_col gap_1 min_h={px(150.)}>
                        if visible.is_empty() {
                            <div py_12 text_sm text_center text_color={theme.muted_foreground}>
                                match todos.filter {
                                    Filter::All => "Nothing to do yet. Add a task above.",
                                    Filter::Active => "Everything is done.",
                                    Filter::Done => "Nothing completed yet.",
                                }
                            </div>
                        } else {
                            for (ix, todo) in visible {
                                {self.render_todo(ix, todo, cx)}
                            }
                        }
                    </div>
                    <div flex flex_col gap_2>
                        <div flex justify_between text_xs text_color={theme.muted_foreground}>
                            "Progress"
                            {format!("{:.0}%", todos.percent_done())}
                        </div>
                        <Progress value={todos.percent_done()} />
                    </div>
                </CardContent>
            </Card>
        }
    }

    fn render_todo(&self, ix: usize, todo: &Todo, cx: &Context<Self>) -> Div {
        let theme = cx.theme();
        let hover_background = theme.accent;
        markup! {
            <div
                flex
                items_center
                justify_between
                gap_2
                pl_3
                rounded={theme.radius_md}
                hover={move |style| style.bg(hover_background)}
            >
                <Checkbox
                    id={("todo", ix)}
                    checked={todo.done}
                    on_change={Self::on_toggle(cx, move |this, done| this.todos.set_done(ix, done))}
                >
                    if todo.done {
                        <div line_through text_color={theme.muted_foreground}>{todo.title.clone()}</div>
                    } else {
                        {todo.title.clone()}
                    }
                </Checkbox>
                <Button
                    id={("delete", ix)}
                    variant={ButtonVariant::Ghost}
                    size={ButtonSize::Icon}
                    on_click={cx.listener(move |this, _, _, cx| this.remove_todo(ix, cx))}
                >
                    "✕"
                </Button>
            </div>
        }
    }

    /// Adds the input's text as a todo when Enter is pressed in it.
    pub(crate) fn on_todo_input(
        &mut self,
        _: Entity<InputState>,
        event: &InputEvent,
        cx: &mut Context<Self>,
    ) {
        if let InputEvent::Submit(text) = event {
            self.add_todo(text, cx);
        }
    }

    /// Removes every completed todo.
    pub(crate) fn clear_done_todos(&mut self, cx: &mut Context<Self>) {
        self.todos.clear_done();
        cx.notify();
    }

    fn add_todo_from_input(&mut self, cx: &mut Context<Self>) {
        let text = self.todo_input.read(cx).text();
        self.add_todo(&text, cx);
    }

    fn add_todo(&mut self, text: &str, cx: &mut Context<Self>) {
        if self.todos.add(text) {
            self.todo_input.update(cx, |state, cx| state.clear(cx));
        }
        cx.notify();
    }

    fn remove_todo(&mut self, ix: usize, cx: &mut Context<Self>) {
        self.todos.remove(ix);
        cx.notify();
    }

    fn set_filter(&mut self, filter: Filter, cx: &mut Context<Self>) {
        self.todos.filter = filter;
        cx.notify();
    }
}

fn filter_variant(selected: bool) -> ButtonVariant {
    if selected {
        ButtonVariant::Secondary
    } else {
        ButtonVariant::Ghost
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_trims_and_rejects_blank_titles() {
        let mut todos = Todos::with_examples();
        assert!(!todos.add("   "));
        assert!(todos.add("  Write tests "));
        assert_eq!(todos.items.last().unwrap().title, "Write tests");
        assert_eq!(todos.items.len(), 4);
    }

    #[test]
    fn filter_keeps_original_indices() {
        let mut todos = Todos::with_examples();
        todos.filter = Filter::Active;
        let indices: Vec<usize> = todos.visible().into_iter().map(|(ix, _)| ix).collect();
        assert_eq!(indices, [1, 2]);
    }

    #[test]
    fn progress_and_clear_done() {
        let mut todos = Todos::with_examples();
        todos.set_done(1, true);
        assert_eq!(todos.done_count(), 2);
        assert!((todos.percent_done() - 200. / 3.).abs() < 0.01);
        todos.clear_done();
        assert_eq!(todos.items.len(), 1);
        assert_eq!(
            Todos {
                items: vec![],
                filter: Filter::All
            }
            .percent_done(),
            0.
        );
    }
}
