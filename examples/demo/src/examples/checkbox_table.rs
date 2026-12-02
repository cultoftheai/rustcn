use gpui::{Context, FontWeight, IntoElement, Render, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const USERS: [(&str, &str, &str); 4] = [
    ("Sarah Chen", "sarah.chen@example.com", "Admin"),
    ("Marcus Rodriguez", "marcus.rodriguez@example.com", "User"),
    ("Priya Patel", "priya.patel@example.com", "User"),
    ("David Kim", "david.kim@example.com", "Editor"),
];

pub struct CheckboxTable {
    selected: [bool; 4],
}

impl CheckboxTable {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            selected: [true, false, false, false],
        }
    }
}

impl Render for CheckboxTable {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let all = cx.entity();
        markup! {
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHead w={px(32.)}>
                            <Checkbox
                                id="select-all-checkbox"
                                checked={self.selected.iter().all(|selected| *selected)}
                                on_change={move |checked, _, cx| all.update(cx, |this, cx| {
                                    this.selected = [checked; 4];
                                    cx.notify();
                                })}
                            />
                        </TableHead>
                        <TableHead>"Name"</TableHead>
                        <TableHead w={px(224.)}>"Email"</TableHead>
                        <TableHead>"Role"</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    for (ix, (name, email, role)) in USERS.into_iter().enumerate() {
                        <TableRow id={("user", ix)} selected={self.selected[ix]}>
                            <TableCell w={px(32.)}>
                                <Checkbox
                                    id={("row-checkbox", ix)}
                                    checked={self.selected[ix]}
                                    on_change={{
                                        let view = view.clone();
                                        move |checked, _, cx| view.update(cx, |this, cx| {
                                            this.selected[ix] = checked;
                                            cx.notify();
                                        })
                                    }}
                                />
                            </TableCell>
                            <TableCell font_weight={FontWeight::MEDIUM}>{name}</TableCell>
                            <TableCell w={px(224.)}>{email}</TableCell>
                            <TableCell>{role}</TableCell>
                        </TableRow>
                    }
                </TableBody>
            </Table>
        }
    }
}
