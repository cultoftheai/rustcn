//! A lucide icon, the icon set of shadcn/ui.

use gpui::{App, StyleRefinement, Window, prelude::*, px, svg};

/// Declares [`IconName`] and the SVG source of each icon from the same list.
macro_rules! icons {
    ($($name:ident => $file:literal,)*) => {
        /// An icon that rustcn ships, named like its file in lucide.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum IconName {
            $(#[doc = concat!("lucide `", $file, "`.")] $name,)*
        }

        impl IconName {
            /// The asset path that [`Assets`](crate::Assets) serves the icon under.
            pub fn path(self) -> &'static str {
                match self {
                    $(Self::$name => concat!("icons/", $file, ".svg"),)*
                }
            }

            /// The asset path that [`Assets`](crate::Assets) serves the filled icon under.
            pub(crate) fn filled_path(self) -> &'static str {
                match self {
                    $(Self::$name => concat!("icons/filled/", $file, ".svg"),)*
                }
            }
        }

        /// The SVG source of every icon, by asset path.
        pub(crate) const ICONS: &[(&str, &[u8])] = &[
            $((
                concat!("icons/", $file, ".svg"),
                include_bytes!(concat!("../assets/icons/", $file, ".svg")),
            ),)*
        ];
    };
}

icons! {
    AppWindow => "app-window",
    Archive => "archive",
    ArrowDown => "arrow-down",
    ArrowLeft => "arrow-left",
    ArrowRight => "arrow-right",
    ArrowUp => "arrow-up",
    ArrowUpDown => "arrow-up-down",
    ArrowUpRight => "arrow-up-right",
    AudioLines => "audio-lines",
    AudioWaveform => "audio-waveform",
    BadgeCheck => "badge-check",
    Bell => "bell",
    Bluetooth => "bluetooth",
    Bold => "bold",
    BookOpen => "book-open",
    BookOpenCheck => "book-open-check",
    Bookmark => "bookmark",
    Bot => "bot",
    Brain => "brain",
    Building2 => "building-2",
    Calculator => "calculator",
    Calendar => "calendar",
    CalendarPlus => "calendar-plus",
    Camera => "camera",
    ChartBar => "chart-bar",
    ChartPie => "chart-pie",
    Check => "check",
    ChevronDown => "chevron-down",
    ChevronLeft => "chevron-left",
    ChevronRight => "chevron-right",
    ChevronUp => "chevron-up",
    ChevronsLeft => "chevrons-left",
    ChevronsRight => "chevrons-right",
    ChevronsUpDown => "chevrons-up-down",
    Circle => "circle",
    CircleAlert => "circle-alert",
    CircleCheck => "circle-check",
    CircleDashed => "circle-dashed",
    CircleDot => "circle-dot",
    CircleFadingArrowUp => "circle-fading-arrow-up",
    CircleFadingPlus => "circle-fading-plus",
    CirclePlus => "circle-plus",
    CircleQuestionMark => "circle-question-mark",
    CircleUserRound => "circle-user-round",
    CircleX => "circle-x",
    ClipboardPaste => "clipboard-paste",
    Clock => "clock",
    Cloud => "cloud",
    Code => "code",
    Columns3 => "columns-3",
    Command => "command",
    Copy => "copy",
    CornerDownLeft => "corner-down-left",
    CreditCard => "credit-card",
    Database => "database",
    Dot => "dot",
    Download => "download",
    Ellipsis => "ellipsis",
    EllipsisVertical => "ellipsis-vertical",
    ExternalLink => "external-link",
    Eye => "eye",
    EyeOff => "eye-off",
    File => "file",
    FileChartColumn => "file-chart-column",
    FileCode => "file-code",
    FileExclamationPoint => "file-exclamation-point",
    FilePen => "file-pen",
    FilePlus => "file-plus",
    FileSearch => "file-search",
    FileText => "file-text",
    FlaskConical => "flask-conical",
    Folder => "folder",
    FolderCode => "folder-code",
    FolderOpen => "folder-open",
    FolderPlus => "folder-plus",
    FolderSearch => "folder-search",
    Forward => "forward",
    Frame => "frame",
    GalleryVerticalEnd => "gallery-vertical-end",
    GitBranch => "git-branch",
    GitCommitHorizontal => "git-commit-horizontal",
    GitFork => "git-fork",
    Globe => "globe",
    GripVertical => "grip-vertical",
    House => "house",
    Image => "image",
    Inbox => "inbox",
    Info => "info",
    Italic => "italic",
    Keyboard => "keyboard",
    Languages => "languages",
    Layers => "layers",
    LayoutDashboard => "layout-dashboard",
    LayoutGrid => "layout-grid",
    List => "list",
    ListChecks => "list-checks",
    ListFilter => "list-filter",
    ListTodo => "list-todo",
    Loader => "loader",
    LoaderCircle => "loader-circle",
    LogOut => "log-out",
    Mail => "mail",
    MailCheck => "mail-check",
    Map => "map",
    Maximize => "maximize",
    MessageCircleDashed => "message-circle-dashed",
    MessageSquare => "message-square",
    Minimize => "minimize",
    Minus => "minus",
    Monitor => "monitor",
    Moon => "moon",
    OctagonX => "octagon-x",
    Palette => "palette",
    PanelLeft => "panel-left",
    PanelsTopLeft => "panels-top-left",
    Paperclip => "paperclip",
    Pencil => "pencil",
    Plus => "plus",
    RefreshCcw => "refresh-ccw",
    RefreshCw => "refresh-cw",
    RotateCcw => "rotate-ccw",
    RotateCw => "rotate-cw",
    Route => "route",
    Save => "save",
    Scissors => "scissors",
    Search => "search",
    Settings => "settings",
    Settings2 => "settings-2",
    Share => "share",
    Shield => "shield",
    ShieldAlert => "shield-alert",
    Smile => "smile",
    Sparkles => "sparkles",
    SquareTerminal => "square-terminal",
    Star => "star",
    Sun => "sun",
    Table => "table",
    Tag => "tag",
    Telescope => "telescope",
    Terminal => "terminal",
    ThumbsDown => "thumbs-down",
    ThumbsUp => "thumbs-up",
    Trash => "trash",
    Trash2 => "trash-2",
    TrendingDown => "trending-down",
    TrendingUp => "trending-up",
    TriangleAlert => "triangle-alert",
    Underline => "underline",
    User => "user",
    UserRoundX => "user-round-x",
    Users => "users",
    VolumeOff => "volume-off",
    Wallet => "wallet",
    WrapText => "wrap-text",
    X => "x",
    ZoomIn => "zoom-in",
    ZoomOut => "zoom-out",
}

/// A 16px icon in the text color of its parent, like lucide's `currentColor`.
/// The app must serve [`Assets`](crate::Assets).
#[derive(IntoElement)]
pub struct Icon {
    name: IconName,
    filled: bool,
    style: StyleRefinement,
}

impl_styled!(Icon);

impl Icon {
    /// Creates the icon `name`.
    pub fn new(name: IconName) -> Self {
        Self {
            name,
            filled: false,
            style: StyleRefinement::default(),
        }
    }

    /// Fills the shape of the icon with its color, like `fill-current` on a lucide icon.
    pub fn filled(mut self, filled: bool) -> Self {
        self.filled = filled;
        self
    }

    /// The asset path of the outlined or filled icon.
    pub(crate) fn path(&self) -> &'static str {
        if self.filled {
            self.name.filled_path()
        } else {
            self.name.path()
        }
    }
}

impl From<IconName> for Icon {
    fn from(name: IconName) -> Self {
        Self::new(name)
    }
}

impl RenderOnce for Icon {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let mut icon = svg()
            .path(self.path())
            .flex_none()
            .size(px(16.))
            .text_color(window.text_style().color);
        icon.style().refine(&self.style);
        icon
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_is_an_svg_file() {
        for (path, bytes) in ICONS {
            let source = std::str::from_utf8(bytes).unwrap_or_default();
            assert!(source.contains("<svg"), "{path}");
        }
    }

    #[test]
    fn icon_path_matches_its_lucide_file() {
        assert_eq!(IconName::Trash2.path(), "icons/trash-2.svg");
    }

    #[test]
    fn icon_is_outlined_by_default() {
        let icon = Icon::new(IconName::Bookmark);
        assert!(!icon.filled);
        assert_eq!(icon.path(), "icons/bookmark.svg");
    }

    #[test]
    fn filled_icon_uses_the_filled_path() {
        let icon = Icon::new(IconName::Bookmark).filled(true);
        assert!(icon.filled);
        assert_eq!(icon.path(), "icons/filled/bookmark.svg");
    }
}
