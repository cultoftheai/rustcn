//! The documentation pages, parsed from the markdown files in `docs/`, in sidebar order.

use crate::examples;
use crate::markdown::parse_page;
use crate::model::Page;

/// Index of the "Introduction" page in [`all`].
pub const INTRODUCTION: usize = 0;
/// Index of the "Components" page in [`all`].
pub const COMPONENTS: usize = 1;

/// Embeds `docs/<name>.md` files as `(name, source)` pairs.
macro_rules! pages {
    ($($name:literal),* $(,)?) => {
        [$(($name, include_str!(concat!("../docs/", $name, ".md")))),*]
    };
}

/// The sections first, then the components and then the AI elements, each in alphabetical order.
const SOURCES: [(&str, &str); 89] = pages![
    "introduction",
    "components",
    "accordion",
    "alert",
    "alert-dialog",
    "aspect-ratio",
    "attachment",
    "avatar",
    "badge",
    "breadcrumb",
    "bubble",
    "button",
    "button-group",
    "calendar",
    "card",
    "carousel",
    "chart",
    "checkbox",
    "code-block",
    "collapsible",
    "combobox",
    "command",
    "context-menu",
    "data-table",
    "date-picker",
    "dialog",
    "drawer",
    "dropdown-menu",
    "empty",
    "field",
    "hover-card",
    "input",
    "input-group",
    "input-otp",
    "item",
    "kbd",
    "label",
    "link",
    "marker",
    "menubar",
    "message",
    "message-scroller",
    "native-select",
    "navigation-menu",
    "pagination",
    "popover",
    "progress",
    "questionnaire",
    "radio-group",
    "resizable",
    "scroll-area",
    "select",
    "separator",
    "sheet",
    "sidebar",
    "skeleton",
    "slider",
    "spinner",
    "switch",
    "table",
    "tabs",
    "textarea",
    "toast",
    "toggle",
    "toggle-group",
    "tooltip",
    "trace",
    "typography",
    "ai-chain-of-thought",
    "ai-chat",
    "ai-checkpoint",
    "ai-confirmation",
    "ai-context",
    "ai-file-tree",
    "ai-inline-citation",
    "ai-message",
    "ai-model-selector",
    "ai-plan",
    "ai-prompt-input",
    "ai-queue",
    "ai-reasoning",
    "ai-sources",
    "ai-stack-trace",
    "ai-subagent",
    "ai-suggestion",
    "ai-task",
    "ai-terminal",
    "ai-test-results",
    "ai-tool"
];

/// The index in [`all`] of the page `docs/<name>.md`.
pub fn index_of(name: &str) -> Option<usize> {
    SOURCES.iter().position(|(source, _)| *source == name)
}

/// Every page. Panics with the file name when a page does not parse, which the tests catch.
pub fn all() -> Vec<Page> {
    let examples = examples::all();
    SOURCES
        .iter()
        .map(|(name, source)| {
            parse_page(source, &examples).unwrap_or_else(|error| panic!("docs/{name}.md: {error}"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_of_finds_pages_by_file_name() {
        assert_eq!(index_of("introduction"), Some(INTRODUCTION));
        assert_eq!(index_of("components"), Some(COMPONENTS));
        assert_eq!(index_of("missing"), None);
    }
}
