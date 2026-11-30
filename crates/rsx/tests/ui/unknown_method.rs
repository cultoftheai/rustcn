use gpui::div;

fn main() {
    let _ = rsx::rsx! { <div not_a_method /> };
}
