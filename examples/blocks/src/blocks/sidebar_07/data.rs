//! The sample data of the block: teams, navigation, projects and the user.

use rustcn::prelude::*;

/// A team of the team switcher.
pub struct Team {
    pub name: &'static str,
    pub logo: IconName,
    pub plan: &'static str,
}

/// The teams of the team switcher.
pub const TEAMS: [Team; 3] = [
    Team {
        name: "Acme Inc",
        logo: IconName::GalleryVerticalEnd,
        plan: "Enterprise",
    },
    Team {
        name: "Acme Corp.",
        logo: IconName::AudioLines,
        plan: "Startup",
    },
    Team {
        name: "Evil Corp.",
        logo: IconName::Terminal,
        plan: "Free",
    },
];

/// A collapsible item of the "Platform" group, with its sub-items.
pub struct NavItem {
    pub title: &'static str,
    pub icon: IconName,
    pub items: &'static [&'static str],
}

/// The items of the "Platform" group. The first one starts open.
pub const NAV_MAIN: [NavItem; 4] = [
    NavItem {
        title: "Playground",
        icon: IconName::SquareTerminal,
        items: &["History", "Starred", "Settings"],
    },
    NavItem {
        title: "Models",
        icon: IconName::Bot,
        items: &["Genesis", "Explorer", "Quantum"],
    },
    NavItem {
        title: "Documentation",
        icon: IconName::BookOpen,
        items: &["Introduction", "Get Started", "Tutorials", "Changelog"],
    },
    NavItem {
        title: "Settings",
        icon: IconName::Settings2,
        items: &["General", "Team", "Billing", "Limits"],
    },
];

/// An item of the "Projects" group.
pub struct Project {
    pub name: &'static str,
    pub icon: IconName,
}

/// The items of the "Projects" group.
pub const PROJECTS: [Project; 3] = [
    Project {
        name: "Design Engineering",
        icon: IconName::Frame,
    },
    Project {
        name: "Sales & Marketing",
        icon: IconName::ChartPie,
    },
    Project {
        name: "Travel",
        icon: IconName::Map,
    },
];

/// The signed-in user of the footer menu.
pub struct User {
    pub name: &'static str,
    pub email: &'static str,
    pub avatar: &'static str,
}

/// The signed-in user.
pub const USER: User = User {
    name: "shadcn",
    email: "m@example.com",
    avatar: "images/shadcn.jpg",
};
