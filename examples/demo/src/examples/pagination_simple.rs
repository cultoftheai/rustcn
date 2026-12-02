use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn pagination_simple() -> impl IntoElement {
    markup! {
        <Pagination>
            <PaginationContent>
                <PaginationItem>
                    <PaginationLink>"1"</PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink active=true>"2"</PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink>"3"</PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink>"4"</PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink>"5"</PaginationLink>
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
