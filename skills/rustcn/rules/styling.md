# Styling

## Contents

- Theme tokens
- No raw colors for status
- Built-in variants first
- Style attributes are for layout
- Text styles on a component replace its own
- Tailwind to GPUI
- Spacing with gap
- size_* when width and height are equal
- truncate
- Wrapping text needs a known width
- Hover cannot restyle text
- Links in centered text
- Translucent gradient stops
- Dark mode
- Conditional styles
- Overlays position themselves

---

## Theme tokens

Read colors, radii and text sizes from `cx.theme()` (the `ActiveTheme` trait, in the rustcn
prelude). The tokens are the shadcn ones in snake case.

| Group | Tokens |
|---|---|
| Surfaces | `background` / `foreground`, `card` / `card_foreground`, `popover` / `popover_foreground`, `muted` / `muted_foreground`, `accent` / `accent_foreground` |
| Intent | `primary` / `primary_foreground`, `secondary` / `secondary_foreground`, `destructive` / `destructive_foreground` |
| Lines | `border`, `input`, `ring` |
| Charts | `chart_1` … `chart_5` |
| Sidebar | `sidebar`, `sidebar_foreground`, `sidebar_primary`, `sidebar_accent`, `sidebar_border`, … |
| Radius | `radius_sm`, `radius_md`, `radius_lg`, `radius_xl`, `radius_2xl` |
| Text size | `text_xs`, `text_sm`, `text_base`, `text_lg`, `text_xl`, `text_2xl`, `text_3xl`, `text_4xl` |
| Fonts | `font_sans`, `font_mono` |

**Incorrect:**

```rust
<div bg={rgb(0x3b82f6)} text_color={gpui::white()}>
    <div text_color={rgb(0x71717a)}>"Secondary text"</div>
</div>
```

**Correct:**

```rust
let theme = cx.theme();
markup! {
    <div bg={theme.primary} text_color={theme.primary_foreground}>
        <div text_color={theme.muted_foreground}>"Secondary text"</div>
    </div>
}
```

Opacity modifiers (`bg-primary/10`) are `theme.primary.opacity(0.1)`.

---

## No raw colors for status

Positive, negative and status values use `Badge` variants or the `destructive` token.

**Incorrect:**

```rust
<div text_color={gpui::green()}>"+20.1%"</div>
<div text_color={gpui::red()}>"-3.2%"</div>
```

**Correct:**

```rust
<Badge variant={BadgeVariant::Secondary}>"+20.1%"</Badge>
<div text_color={theme.destructive}>"-3.2%"</div>
```

If the design needs a color the theme does not have (a success green), ask the user before you
add one. Then define it once, for both modes, next to the view, not inline in markup.

---

## Built-in variants first

**Incorrect:**

```rust
<Button bg={theme.background} border_1 border_color={theme.input}>"Click me"</Button>
```

**Correct:**

```rust
<Button variant={ButtonVariant::Outline}>"Click me"</Button>
```

Variants: `ButtonVariant` (Primary, Secondary, Destructive, Outline, Ghost, Link), `ButtonSize`
(ExtraSmall, Small, Medium, Large, IconExtraSmall, IconSmall, Icon, IconLarge), `BadgeVariant`,
`AlertVariant`, `ItemVariant`, `ToggleVariant`, `CardSize`, `TabsListVariant`, `BubbleVariant`,
`TypographyVariant`, and the sizes of each component. Read the component source for the list.

---

## Style attributes are for layout

Every component accepts GPUI style methods (`w_full`, `max_w`, `mt_4`, `flex_1`, `gap_2`). Use
them to place and size the component, not to restyle it.

**Incorrect:**

```rust
<Card bg={theme.primary} text_color={theme.primary_foreground} rounded_none>...</Card>
```

**Correct:**

```rust
<Card w_full max_w={px(448.)} mx_auto>...</Card>
```

To change how a component looks, in order: a built-in variant or size, a theme token, then
(after asking the user) a change of the theme itself.

Text that is not a component uses `Typography` (`H1`–`H4`, `P`, `Lead`, `Large`, `Small`,
`Muted`, `Blockquote`, `InlineCode`) rather than hand-picked sizes and weights.

---

## Text styles on a component replace its own

GPUI keeps one text style per element, and a style attribute replaces it whole. A
`text_center`, `font_weight` or `text_color` on most components drops the text color, size
and line height that the component set: a `CardDescription` with `text_center` loses its
muted color. Put the text style on an inner `div`; it inherits the rest.

**Incorrect:**

```rust
<CardDescription text_center>"Login with your Apple or Google account"</CardDescription>
```

**Correct:**

```rust
<CardDescription>
    <div text_center>"Login with your Apple or Google account"</div>
</CardDescription>
```

These components merge a text style into their own, so an attribute on them is fine:
`Button`, `Badge`, `Link`, `Typography`, `FieldLabel`, `FieldDescription`, `Input`, `Textarea`,
`SidebarMenuButton` and `SidebarMenuSubButton`. To restyle the text of another component
on purpose (a larger `CardTitle`), set every text property it had: `text_size`,
`line_height` and `font_weight`.

---

## Tailwind to GPUI

One spacing unit is 4px, as in Tailwind.

| Tailwind | GPUI attribute |
|---|---|
| `flex flex-col items-center justify-between` | `flex flex_col items_center justify_between` |
| `gap-1.5`, `px-2.5`, `mt-4` | `gap_1p5`, `px_2p5`, `mt_4` |
| `w-full`, `h-full`, `size-full` | `w_full`, `h_full`, `size_full` |
| `w-[320px]`, `max-w-md` | `w={px(320.)}`, `max_w={px(448.)}` |
| `w-2/3` | `w={relative(2. / 3.)}` |
| `flex-1`, `shrink-0`, `min-w-0` | `flex_1`, `flex_none`, `min_w_0` |
| `grid grid-cols-3 col-span-2` | `grid grid_cols={3} col_span={2}` |
| `border`, `border-b` | `border_1 border_color={theme.border}`, `border_b_1 border_color={theme.border}` |
| `rounded-lg` | `rounded={theme.radius_lg}` |
| `text-sm text-muted-foreground` | `text_size={theme.text_sm} text_color={theme.muted_foreground}` |
| `font-medium` | `font_weight={FontWeight::MEDIUM}` |
| `font-mono` | `font_family={theme.font_mono.clone()}` |
| `leading-none` | `line_height={relative(1.)}` |
| `relative` / `absolute top-2 right-2` | `relative` / `absolute top_2 right_2` |
| `overflow-hidden` | `overflow_hidden` |
| `hover:bg-accent` | `id="x" hover={|style| style.bg(theme.accent)}` (needs an id) |
| `cursor-pointer` | `cursor_pointer` |

`px()` takes an `f32`: `px(16.)`, not `px(16)`.

---

## Spacing with gap

Space siblings with `gap_*` on a flex or grid parent. Margins on every child drift apart when
children are added, removed or hidden.

**Incorrect:**

```rust
<div>
    <Input state={&self.name} mb_4 />
    <Input state={&self.email} mb_4 />
    <Button>"Submit"</Button>
</div>
```

**Correct:**

```rust
<div flex flex_col gap_4>
    <Input state={&self.name} />
    <Input state={&self.email} />
    <Button>"Submit"</Button>
</div>
```

`ml_auto` to push one item to the end of a row is fine.

---

## size_* when width and height are equal

`size_8` or `size={px(32.)}`, not `w_8 h_8`. `Button` hides `Styled::size` with its own
`size(ButtonSize)`; give a button an exact box with `w` and `h`.

---

## truncate

One-line text that may overflow uses `truncate`, not `overflow_hidden` + `text_ellipsis` +
`whitespace_nowrap`. For a fixed number of lines: `line_clamp={2}`.

---

## Wrapping text needs a known width

GPUI measures text before it knows the width of a flexible box. A text column that can wrap
must get its width from its parent, or it lays out as one long line and overflows.

**Incorrect:**

```rust
<div flex items_center gap_3>
    <Avatar fallback="CN" />
    <div flex flex_col>
        <div>{title}</div>
        <div text_color={theme.muted_foreground}>{long_description}</div>
    </div>
</div>
```

**Correct:**

```rust
<div flex items_center gap_3>
    <Avatar fallback="CN" />
    <div flex flex_col flex_1 min_w_0>
        <div truncate>{title}</div>
        <div text_color={theme.muted_foreground}>{long_description}</div>
    </div>
</div>
```

- A text column beside an icon, avatar or button: `flex_1 min_w_0`.
- A text column in a centered flex column: `w_full`.
- A floating panel with wrapping text: a pixel width, not `w_full max_w`.

A column of wrapping text sized with `w_full max_w` can be measured one line short when its
parent centers it: the card in it is squeezed and its content painted past the bottom. Give
the column a pixel width, computed from the window.

**Incorrect:**

```rust
<div size_full flex flex_col items_center justify_center p={padding}>
    <div w_full max_w={px(384.)} flex flex_col gap_6>
        <Card>...</Card>
        <FieldDescription>{terms}</FieldDescription>
    </div>
</div>
```

**Correct:**

```rust
let width = (window.viewport_size().width - padding * 2.).min(px(384.));
markup! {
    <div size_full flex flex_col items_center justify_center p={padding}>
        <div w={width} flex flex_col gap_6>
            <Card>...</Card>
            <FieldDescription>{terms}</FieldDescription>
        </div>
    </div>
}
```

---

## Hover cannot restyle text

GPUI lays text out before it knows which element the pointer is over. A `hover` style that
underlines or recolors text (`hover:underline`, `hover:text-primary`) never shows; only box
styles such as `bg` change. For a link, use `Link`: it tracks its hover and lays its text
out again. Style it with `underline` to keep it underlined.

**Incorrect:**

```rust
<div id="forgot-password" ml_auto cursor_pointer hover={|style| style.underline()}>
    "Forgot your password?"
</div>
```

**Correct:**

```rust
<Link id="forgot-password" ml_auto>"Forgot your password?"</Link>
<Link id="sign-up" underline hover_text_color={theme.primary}>"Sign up"</Link>
```

---

## Links in centered text

When an underlined link wraps in centered text, GPUI draws its second line of underline from
the left edge of the box, not under the text. Underline each word of the link, not the whole
range. See `linked_text.rs` in login-04: a `StyledText` with one `HighlightStyle` per word,
inside an `InteractiveText` for the hover color.

**Incorrect:**

```rust
let text = StyledText::new(TERMS).with_highlights(vec![(39..55, underline), (60..74, underline)]);
```

**Correct:**

```rust
let words = [39..44, 45..47, 48..55, 60..67, 68..74];
let text = StyledText::new(TERMS).with_highlights(words.map(|word| (word, underline)));
```

---

## Translucent gradient stops

GPUI does not interpolate a translucent color stop like CSS. Blend the translucent color over
the surface first, and use opaque stops.

**Incorrect:**

```rust
<Card bg={linear_gradient(
    0.,
    linear_color_stop(theme.primary.opacity(0.05), 0.),
    linear_color_stop(theme.card, 1.),
)}>
    ...
</Card>
```

**Correct:**

```rust
<Card bg={linear_gradient(
    0.,
    linear_color_stop(theme.card.blend(theme.primary.opacity(0.05)), 0.),
    linear_color_stop(theme.card, 1.),
)}>
    ...
</Card>
```

`bg-linear-to-t from-primary/5 to-card` is the bottom-to-top gradient above. See
`card_background` in dashboard-01's `section_cards.rs`.

---

## Dark mode

The tokens change with the theme. `Theme::toggle(cx)` or `Theme::set_mode(ThemeMode::Dark, cx)`
switches every window at once. Never branch on the mode for a color that a token covers.
Branch on `cx.theme().mode() == ThemeMode::Dark` only for a color that has no token (an image
tint, a brand color).

---

## Conditional styles

Use `.when(condition, |el| ...)` and `.when_some(option, |el, value| ...)` from
`gpui::prelude::*`, or compute the value before `markup!`. Don't duplicate a whole subtree
with `if` to change one attribute.

**Incorrect:**

```rust
if selected {
    <div flex gap_2 p_2 bg={theme.accent}>{label}</div>
} else {
    <div flex gap_2 p_2>{label}</div>
}
```

**Correct:**

```rust
{div().flex().gap_2().p_2().when(selected, |row| row.bg(theme.accent)).child(label)}
```

Or, for a component, prefer its state setter: `is_active={selected}`, `selected={selected}`,
`variant={if selected { ItemVariant::Muted } else { ItemVariant::Default }}`.

---

## Overlays position themselves

`Dialog`, `AlertDialog`, `Sheet`, `Drawer`, `Popover`, `DropdownMenu`, `ContextMenu`, `Tooltip`,
`HoverCard` and `Select` paint above the page and place themselves. Don't wrap them in
`deferred`, `anchored`, `absolute` or `occlude`. Use their `side`, `align` and `side_offset`
setters to place a popup.
