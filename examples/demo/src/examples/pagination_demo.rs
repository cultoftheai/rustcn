use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn pagination_demo() -> impl IntoElement {
    markup! {
        <Pagination>
            <PaginationContent>
                <PaginationItem>
                    <PaginationPrevious />
                </PaginationItem>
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
                    <PaginationEllipsis />
                </PaginationItem>
                <PaginationItem>
                    <PaginationNext />
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
