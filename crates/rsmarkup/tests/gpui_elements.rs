//! Builds real gpui elements with `markup!`, without opening a window.

use gpui::{AnyElement, Div, SharedString, Stateful, div, prelude::*};
use rsmarkup::prelude::*;

fn list(items: &[&'static str], header: bool) -> Div {
    markup! {
        <div flex flex_col>
            if header { "Items" }
            for item in items.iter().copied() {
                <div px_2>{item}</div>
            }
            match items.len() {
                0 => "empty",
                n => { {SharedString::from(n.to_string())} }
            }
        </div>
    }
}

#[test]
fn styled_div() {
    let element: Div = markup! { <div flex gap_2 text_color={gpui::red()}>"hello"</div> };
    let _: AnyElement = element.into_any_element();
}

#[test]
fn id_gives_stateful_div() {
    let element: Stateful<Div> = markup! {
        <div id="row" flex cursor_pointer on:click={|_, _, _| {}}>"click me"</div>
    };
    let _: AnyElement = element.into_any_element();
}

#[test]
fn nested_children() {
    let element: Div = markup! {
        <div flex flex_col>
            <div>"a"</div>
            <div id="b">{SharedString::from("b")}</div>
            <gpui::div />
        </div>
    };
    let _: AnyElement = element.into_any_element();
}

#[test]
fn multi_root_is_a_fragment() {
    let fragment: Fragment = markup! { "a" <div /> {SharedString::from("c")} };
    assert_eq!(fragment.into_iter().count(), 3);
}

#[test]
fn fragment_root_is_a_fragment() {
    let fragment: Fragment = markup! { <><div /></> };
    assert_eq!(fragment.into_iter().count(), 1);
}

#[test]
fn fragment_as_children() {
    let parent: Div = div().children(markup! { "a" <div /> });
    let spread: Div = markup! { <div>{..markup! { "b" <div /> }}</div> };
    let _: AnyElement = parent.into_any_element();
    let _: AnyElement = spread.into_any_element();
}

#[test]
fn control_flow_with_elements() {
    let _: AnyElement = list(&["a", "b"], true).into_any_element();
    let _: AnyElement = list(&[], false).into_any_element();
}

#[test]
fn control_flow_in_fragment() {
    let fragment: Fragment = markup! {
        <>
            for _ in 0..3 { <div /> }
            if false { "hidden" }
        </>
    };
    assert_eq!(fragment.into_iter().count(), 3);
}

#[test]
fn fragment_as_slot_element() {
    let _: AnyElement = markup! { <>"a" <div /></> }.into_any_element();
}
