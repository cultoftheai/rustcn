//! Checks the exact builder calls `markup!` generates, using a builder that records them.

use rsmarkup::prelude::*;

/// A builder that records every method call made on it.
#[derive(Default)]
struct Mock {
    calls: Vec<String>,
}

/// A prop value printed with `Debug`.
#[derive(Debug)]
enum Variant {
    Primary,
}

/// A child value that can be written into the call log.
trait Describe {
    fn describe(self) -> String;
}

impl Describe for &str {
    fn describe(self) -> String {
        self.to_string()
    }
}

impl Describe for String {
    fn describe(self) -> String {
        self
    }
}

impl Describe for i32 {
    fn describe(self) -> String {
        self.to_string()
    }
}

impl Describe for Mock {
    fn describe(self) -> String {
        self.log()
    }
}

impl Mock {
    fn new() -> Self {
        Self::default().record("new")
    }

    /// The recorded calls joined like a method chain, e.g. `new.flag().child(a)`.
    fn log(&self) -> String {
        self.calls.join(".")
    }

    fn record(mut self, call: impl Into<String>) -> Self {
        self.calls.push(call.into());
        self
    }

    fn child(self, child: impl Describe) -> Self {
        let child = child.describe();
        self.record(format!("child({child})"))
    }

    fn children<T: Describe>(self, children: impl IntoIterator<Item = T>) -> Self {
        let children: Vec<String> = children.into_iter().map(Describe::describe).collect();
        self.record(format!("children({})", children.join(", ")))
    }

    fn flag(self) -> Self {
        self.record("flag()")
    }

    fn label(self, label: &str) -> Self {
        self.record(format!("label({label})"))
    }

    fn size(self, size: i32) -> Self {
        self.record(format!("size({size})"))
    }

    fn checked(self, checked: bool) -> Self {
        self.record(format!("checked({checked})"))
    }

    fn disabled(self, disabled: bool) -> Self {
        self.record(format!("disabled({disabled})"))
    }

    fn variant(self, variant: Variant) -> Self {
        self.record(format!("variant({variant:?})"))
    }

    fn pair(self, a: i32, b: i32) -> Self {
        self.record(format!("pair({a}, {b})"))
    }

    fn on_click(self, handler: impl Fn() -> String) -> Self {
        self.record(format!("on_click({})", handler()))
    }

    fn footer(self, footer: Mock) -> Self {
        self.record(format!("footer({})", footer.log()))
    }

    fn header(self, header: Fragment) -> Self {
        self.record(format!("header({})", header.into_iter().count()))
    }
}

/// A lowercase constructor, used as `<mock>`.
fn mock() -> Mock {
    Mock::default().record("mock")
}

mod mocks {
    pub(crate) use super::{Mock, mock};
}

fn sign(n: i32) -> String {
    markup! {
        <Mock>
            if n > 0 { "pos" } else if n < 0 { "neg" } else { "zero" }
        </Mock>
    }
    .log()
}

fn maybe(show: bool) -> String {
    markup! { <Mock>"a" if show { "b" } "c"</Mock> }.log()
}

fn unwrap(value: Option<&str>) -> String {
    markup! { <Mock>if let Some(v) = value { {v} } else { "none" }</Mock> }.log()
}

fn classify(n: i32) -> String {
    markup! {
        <Mock>
            match n {
                0 => "zero",
                n if n < 0 => { "neg" {n} }
                1 => { {n * 10} },
                _ => <Mock flag />,
            }
        </Mock>
    }
    .log()
}

#[test]
fn constructors() {
    assert_eq!(markup! { <Mock /> }.log(), "new");
    assert_eq!(markup! { <Mock></Mock> }.log(), "new");
    assert_eq!(markup! { <mock /> }.log(), "mock");
    assert_eq!(markup! { <mocks::Mock></mocks::Mock> }.log(), "new");
    assert_eq!(markup! { <mocks::mock /> }.log(), "mock");
}

#[test]
fn attribute_forms_in_source_order() {
    let disabled = true;
    let mock = markup! {
        <Mock
            flag
            label="Save"
            size=10
            checked=false
            variant={Variant::Primary}
            pair={1, 2}
            {disabled}
            on:click={|| "clicked".to_string()}
        />
    };
    assert_eq!(
        mock.log(),
        "new.flag().label(Save).size(10).checked(false).variant(Primary).pair(1, 2)\
         .disabled(true).on_click(clicked)"
    );
}

#[test]
fn slot_values() {
    let mock = markup! {
        <Mock footer=<Mock flag>"Ok"</Mock> header=<>"a" <gpui::div /></> />
    };
    assert_eq!(mock.log(), "new.footer(new.flag().child(Ok)).header(2)");
}

#[test]
fn static_children() {
    let mock = markup! {
        <Mock>
            "text"
            {40 + 2}
            {..["a", "b"]}
            <Mock flag />
            <>"x" {String::from("y")}</>
        </Mock>
    };
    assert_eq!(
        mock.log(),
        "new.child(text).child(42).children(a, b).child(new.flag()).child(x).child(y)"
    );
}

#[test]
fn nested_elements() {
    let mock = markup! {
        <Mock>
            <Mock size=1>
                <mock>"deep"</mock>
            </Mock>
        </Mock>
    };
    assert_eq!(mock.log(), "new.child(new.size(1).child(mock.child(deep)))");
}

#[test]
fn attributes_before_control_flow_children() {
    let hidden = false;
    let mock = markup! { <Mock flag size=3>if hidden { "never" } "end"</Mock> };
    assert_eq!(mock.log(), "new.flag().size(3).child(end)");
}

#[test]
fn if_else_if_else() {
    assert_eq!(sign(5), "new.child(pos)");
    assert_eq!(sign(-5), "new.child(neg)");
    assert_eq!(sign(0), "new.child(zero)");
}

#[test]
fn if_without_else() {
    assert_eq!(maybe(true), "new.child(a).child(b).child(c)");
    assert_eq!(maybe(false), "new.child(a).child(c)");
}

#[test]
fn if_let() {
    assert_eq!(unwrap(Some("v")), "new.child(v)");
    assert_eq!(unwrap(None), "new.child(none)");
}

#[test]
fn for_with_pattern() {
    let pairs = [("a", 1), ("b", 2)];
    let mock = markup! {
        <Mock>
            for (i, (name, n)) in pairs.into_iter().enumerate() {
                {format!("{i}:{name}")} {n}
            }
        </Mock>
    };
    assert_eq!(mock.log(), "new.child(0:a).child(1).child(1:b).child(2)");
}

#[test]
fn match_with_guards_and_arm_bodies() {
    assert_eq!(classify(0), "new.child(zero)");
    assert_eq!(classify(-3), "new.child(neg).child(-3)");
    assert_eq!(classify(1), "new.child(10)");
    assert_eq!(classify(7), "new.child(new.flag())");
}

#[test]
fn nested_control_flow() {
    let rows = [Some(1), None, Some(3)];
    let mock = markup! {
        <Mock>
            if rows.len() > 1 {
                for row in rows {
                    match row {
                        Some(n) if n > 2 => <Mock size={n} />,
                        Some(n) => { {n} }
                        None => "-",
                    }
                }
            }
        </Mock>
    };
    assert_eq!(mock.log(), "new.child(1).child(-).child(new.size(3))");
}

#[test]
fn fragment_with_control_flow_is_flattened() {
    let mock = markup! {
        <Mock>
            <>"a" for n in 1..3 { <Mock size={n} /> }</>
            <Mock>if true { <>"b" "c"</> }</Mock>
        </Mock>
    };
    assert_eq!(
        mock.log(),
        "new.child(a).child(new.size(1)).child(new.size(2)).child(new.child(b).child(c))"
    );
}
