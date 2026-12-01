use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

struct Person {
    username: &'static str,
    avatar: &'static str,
    email: &'static str,
}

const PEOPLE: [Person; 3] = [
    Person {
        username: "shadcn",
        avatar: "images/shadcn.jpg",
        email: "shadcn@vercel.com",
    },
    Person {
        username: "maxleiter",
        avatar: "images/maxleiter.png",
        email: "maxleiter@vercel.com",
    },
    Person {
        username: "evilrabbit",
        avatar: "images/evilrabbit.png",
        email: "evilrabbit@vercel.com",
    },
];

pub fn item_group() -> impl IntoElement {
    markup! {
        <ItemGroup max_w={px(384.)}>
            for (ix, person) in PEOPLE.iter().enumerate() {
                <Item id={("item_group", ix)} variant={ItemVariant::Outline}>
                    <ItemMedia>
                        <Avatar image={person.avatar} fallback={&person.username[..1]} grayscale=true />
                    </ItemMedia>
                    <ItemContent>
                        <ItemTitle>{person.username}</ItemTitle>
                        <ItemDescription>{person.email}</ItemDescription>
                    </ItemContent>
                    <ItemActions>
                        <Button
                            id={("item_group", ix)}
                            variant={ButtonVariant::Ghost}
                            size={ButtonSize::Icon}
                            rounded_full
                        >
                            {Icon::new(IconName::Plus)}
                        </Button>
                    </ItemActions>
                </Item>
            }
        </ItemGroup>
    }
}
