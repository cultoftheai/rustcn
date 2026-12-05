# Icons

rustcn ships the lucide icons, the icon set of shadcn/ui, as `IconName`. `Icon::new(name)` renders
one at 16px in the text color of its parent.

---

## Render icons with Icon

```rust
{Icon::new(IconName::Settings)}
{Icon::new(IconName::CircleAlert).text_color(theme.destructive)}
{Icon::new(IconName::Bookmark).filled(true)}
```

An icon is an element: put it in braces as a child. It inherits the text color, so a muted row
gets a muted icon without setting anything.

---

## Icons in buttons use icon_start and icon_end

**Incorrect:**

```rust
<Button>
    <div mr_2>{Icon::new(IconName::Search).size_4()}</div>
    "Search"
</Button>
```

**Correct:**

```rust
<Button icon_start={IconName::Search}>"Search"</Button>
<Button icon_end={IconName::ArrowRight}>"Next"</Button>
<Button variant={ButtonVariant::Outline} size={ButtonSize::Icon}>{Icon::new(IconName::Plus)}</Button>
```

An icon-only button has an `Icon` size (`IconExtraSmall`, `IconSmall`, `Icon`, `IconLarge`). Give
it a `Tooltip` that names the action.

---

## No sizing on icons inside components

Components size the icons they hold: `Button`, `DropdownMenuItem`, `SidebarMenuButton`,
`Alert` (`icon=`), `EmptyMedia`, `InputGroupAddon`, `TraceIcon`, `ItemMedia`. Don't add
`size_4` or margins to them. Size an icon only when it stands alone or the design asks for a
different size.

**Incorrect:**

```rust
<DropdownMenuItem>{Icon::new(IconName::Settings).size_4().mr_2()} "Settings"</DropdownMenuItem>
```

**Correct:**

```rust
<DropdownMenuItem>{Icon::new(IconName::Settings)} "Settings"</DropdownMenuItem>
```

---

## Pass IconName values

Store and pass `IconName`, not a string looked up in a map.

**Incorrect:**

```rust
struct NavItem { title: &'static str, icon: &'static str }
fn icon_for(name: &str) -> IconName { match name { "home" => IconName::House, _ => IconName::Circle } }
```

**Correct:**

```rust
struct NavItem { title: &'static str, icon: IconName }
const NAV: [NavItem; 2] = [
    NavItem { title: "Home", icon: IconName::House },
    NavItem { title: "Inbox", icon: IconName::Inbox },
];
```

---

## When an icon is missing

`IconName` holds the icons the components and examples use, not all of lucide. Check the
`icons!` list in `rustcn/src/icon.rs` before you name one. If the icon you need is missing:

- In the rustcn repository: copy `<name>.svg` unchanged from
  `https://unpkg.com/lucide-static@latest/icons/` to `crates/rustcn/assets/icons/` and add it to
  the `icons!` list, in alphabetical order.
- In an app: serve the SVG from your own `AssetSource` and render it like rustcn does:
  `svg().path("icons/my-icon.svg").size_4().flex_none().text_color(...)`. Or pick the closest
  existing icon and tell the user.
