//! The badge row and separators.

use gpui::{Div, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use super::section;

const BADGES: [(BadgeVariant, &str); 4] = [
    (BadgeVariant::Primary, "Primary"),
    (BadgeVariant::Secondary, "Secondary"),
    (BadgeVariant::Destructive, "Destructive"),
    (BadgeVariant::Outline, "Outline"),
];

/// All badge variants, separated from a row of links by horizontal and vertical separators.
pub fn badges(theme: &Theme) -> Div {
    let preview = markup! {
        <div flex flex_col gap_4>
            <div flex items_center gap_2>
                for (variant, name) in BADGES {
                    <Badge {variant}>{name}</Badge>
                }
            </div>
            <Separator />
            <div flex items_center gap_4 h_5 text_sm>
                "Blog"
                <Separator orientation={SeparatorOrientation::Vertical} />
                "Docs"
                <Separator orientation={SeparatorOrientation::Vertical} />
                "Source"
            </div>
        </div>
    };
    section(
        "Badges & separators",
        "Badge variants and a vertical separator between inline items.",
        preview,
        theme,
    )
}
