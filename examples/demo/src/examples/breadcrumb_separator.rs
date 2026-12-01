use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn breadcrumb_separator() -> impl IntoElement {
    markup! {
        <Breadcrumb>
            <BreadcrumbItem>
                <BreadcrumbLink>"Home"</BreadcrumbLink>
            </BreadcrumbItem>
            <BreadcrumbSeparator>
                {Icon::new(IconName::Dot).size_3p5()}
            </BreadcrumbSeparator>
            <BreadcrumbItem>
                <BreadcrumbLink>"Components"</BreadcrumbLink>
            </BreadcrumbItem>
            <BreadcrumbSeparator>
                {Icon::new(IconName::Dot).size_3p5()}
            </BreadcrumbSeparator>
            <BreadcrumbItem>
                <BreadcrumbPage>"Breadcrumb"</BreadcrumbPage>
            </BreadcrumbItem>
        </Breadcrumb>
    }
}
