/// Implements [`gpui::Styled`] for components that keep their refinement in a `style` field.
macro_rules! impl_styled {
    ($($component:ty),* $(,)?) => {$(
        impl gpui::Styled for $component {
            fn style(&mut self) -> &mut gpui::StyleRefinement {
                &mut self.style
            }
        }
    )*};
}

/// Implements [`gpui::ParentElement`] for components that keep their children in a `children` field.
macro_rules! impl_parent_element {
    ($($component:ty),* $(,)?) => {$(
        impl gpui::ParentElement for $component {
            fn extend(&mut self, elements: impl IntoIterator<Item = gpui::AnyElement>) {
                self.children.extend(elements);
            }
        }
    )*};
}
