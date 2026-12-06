# Component Composition

## Contents

- Items always inside their group
- Slots versus parts
- Card structure
- Choosing between overlay components
- Overlays always get a title
- No popups inside a Dialog, Sheet or Drawer
- Loading buttons
- TabsTrigger inside TabsList
- Avatar always gets a fallback
- Callouts use Alert
- Empty states use Empty
- Toasts use Toaster
- Use components instead of custom markup

---

## Items always inside their group

Never put items straight into the content container.

**Incorrect:**

```rust
<SelectContent>
    <SelectItem value="apple">"Apple"</SelectItem>
    <SelectItem value="banana">"Banana"</SelectItem>
</SelectContent>
```

**Correct:**

```rust
<SelectContent>
    <SelectGroup>
        <SelectItem value="apple">"Apple"</SelectItem>
        <SelectItem value="banana">"Banana"</SelectItem>
    </SelectGroup>
</SelectContent>
```

| Item | Group |
|---|---|
| `SelectItem`, `SelectLabel` | `SelectGroup` |
| `DropdownMenuItem`, `DropdownMenuLabel`, `DropdownMenuSub` | `DropdownMenuGroup` |
| `ContextMenuItem`, `ContextMenuLabel` | `ContextMenuGroup` |
| `MenubarItem` | `MenubarGroup` |
| `CommandItem` | `CommandGroup` (with `heading`), inside `CommandList` |
| `ComboboxItem` | `ComboboxGroup` |
| `TabsTrigger` | `TabsList` |
| `SidebarMenuButton` | `SidebarMenuItem` inside `SidebarMenu` |
| `MessageScrollerItem` | `MessageScrollerContent` |
| `Message` (consecutive, same sender) | `MessageGroup` |
| `Bubble` (stacked) | `BubbleGroup` |
| `Attachment` (in a row) | `AttachmentGroup` |

Separate groups with the matching separator (`DropdownMenuSeparator`, `SelectSeparator`,
`CommandSeparator`).

---

## Slots versus parts

- A part with one fixed place is a **slot setter** on its parent: `title`, `description`,
  `footer`, `trigger`, `action`, `icon`, `media`, `image`, `fallback`, `badge`, `count`,
  `sidebar`, `avatar`, `header`.
- A part you arrange or repeat is its **own element**: `CardHeader`, `TableRow`,
  `SelectItem`, `TabsTrigger`, `FieldLabel`, `ItemContent`.

If a shadcn part has no element in `rustcn::prelude`, look for the slot on its parent before
building it by hand.

---

## Card structure

Use the full composition. Don't put the title, the text and the buttons all in `CardContent`.

**Incorrect:**

```rust
<Card>
    <CardContent>
        <div font_weight={FontWeight::SEMIBOLD}>"Team Members"</div>
        <div text_color={theme.muted_foreground}>"Manage your team."</div>
        {members}
        <Button>"Invite"</Button>
    </CardContent>
</Card>
```

**Correct:**

```rust
<Card>
    <CardHeader>
        <CardTitle>"Team Members"</CardTitle>
        <CardDescription>"Manage your team."</CardDescription>
        <CardAction>
            <Button variant={ButtonVariant::Outline} size={ButtonSize::Small}>"Export"</Button>
        </CardAction>
    </CardHeader>
    <CardContent>{members}</CardContent>
    <CardFooter>
        <Button>"Invite"</Button>
    </CardFooter>
</Card>
```

`size={CardSize::Small}` tightens the padding. Media that reaches the card edges goes first, before
`CardHeader`.

---

## Choosing between overlay components

| Use case | Component |
|---|---|
| Focused task that needs input | `Dialog` |
| Confirming a destructive action | `AlertDialog` |
| Side panel with details or filters | `Sheet` |
| Bottom panel, swipeable | `Drawer` |
| Small content on click | `Popover` |
| Preview on hover | `HoverCard` |
| A label for an icon button | `Tooltip` |
| Actions for an element | `DropdownMenu` (click), `ContextMenu` (right click) |
| Search and run commands | `CommandDialog` + `Command` |

---

## Overlays always get a title

`Dialog`, `AlertDialog`, `Sheet` and `Drawer` take `title` and `description` slots. Always set
`title`. Buttons go in the `footer` slot (`DialogFooter`, `SheetFooter`, `DrawerFooter`); the body
is the children.

```rust
<Dialog
    open={self.open}
    title="Edit profile"
    description="Make changes to your profile here. Click save when you're done."
    footer=<DialogFooter>
        <Button variant={ButtonVariant::Outline} on:click={cx.listener(|this, _, _, cx| {
            this.open = false;
            cx.notify();
        })}>"Cancel"</Button>
        <Button>"Save changes"</Button>
    </DialogFooter>
    on_close={move |_, cx| view.update(cx, |this, cx| {
        this.open = false;
        cx.notify();
    })}
>
    <FieldGroup>...</FieldGroup>
</Dialog>
```

`AlertDialog` has `cancel="Cancel"` and `action=<Button variant={ButtonVariant::Destructive}>...`
slots instead of a footer.

---

## No popups inside a Dialog, Sheet or Drawer

`Dialog`, `AlertDialog`, `Sheet` and `Drawer` paint their panel in GPUI's deferred pass.
A popup that opens inside the panel (`Select`, `NativeSelect`, `Combobox`, `DropdownMenu`,
`Popover`, `HoverCard`, `Tooltip`) asks for another deferred pass, and GPUI panics:
`cannot call defer_draw during deferred drawing`. In an overlay, use controls that do not
pop up: `RadioGroup`, `ToggleGroup`, `Checkbox`, `Switch`, `Input`. Or move the choice out
of the overlay. The sheet of a `Sidebar` below 768px is the exception: it is painted in place,
so the `DropdownMenu`s of the sidebar open in it.

**Incorrect:**

```rust
<Drawer open={self.open} title="Edit section" on_close={...}>
    <Field>
        <FieldLabel>"Status"</FieldLabel>
        <Select value={Some(self.status.clone())} on_change={...} trigger=<SelectTrigger w_full />>
            <SelectContent>...</SelectContent>
        </Select>
    </Field>
</Drawer>
```

**Correct:**

```rust
<Drawer open={self.open} title="Edit section" on_close={...}>
    <Field>
        <FieldLabel>"Status"</FieldLabel>
        <ToggleGroup variant={ToggleVariant::Outline} value={vec![self.status.clone()]} on_change={...}>
            <ToggleGroupItem value="in-process">"In Process"</ToggleGroupItem>
            <ToggleGroupItem value="done">"Done"</ToggleGroupItem>
        </ToggleGroup>
    </Field>
</Drawer>
```

---

## Loading buttons

There is no `loading` setter. Disable the button and put a `Spinner` in its spinner slot.

**Incorrect:**

```rust
<Button>{if self.saving { "Saving..." } else { "Save" }}</Button>
```

**Correct:**

```rust
if self.saving {
    <Button disabled=true spinner_start=<Spinner />>"Saving..."</Button>
} else {
    <Button on:click={cx.listener(Self::save)}>"Save"</Button>
}
```

`Badge` has the same `spinner_start` / `spinner_end` slots.

---

## TabsTrigger inside TabsList

```rust
<Tabs value={self.tab.clone()} on_change={...}>
    <TabsList>
        <TabsTrigger value="account">"Account"</TabsTrigger>
        <TabsTrigger value="password">"Password"</TabsTrigger>
    </TabsList>
    <TabsContent value="account">...</TabsContent>
    <TabsContent value="password">...</TabsContent>
</Tabs>
```

`TabsListVariant::Line` gives underlined tabs; `TabsOrientation::Vertical` puts the list on the side.

---

## Avatar always gets a fallback

The fallback shows while the image loads and when it fails.

```rust
<Avatar image="images/user.png" fallback="JD" />
```

Several avatars: `AvatarGroup` with `count=<AvatarGroupCount>"+3"</AvatarGroupCount>`.

---

## Callouts use Alert

```rust
<Alert
    icon={Icon::new(IconName::Info)}
    title="Heads up!"
    description="You can add components to your app using the CLI."
/>
<Alert variant={AlertVariant::Destructive} icon={Icon::new(IconName::CircleAlert)} title="Error" description="Your session has expired." />
```

---

## Empty states use Empty

```rust
<Empty>
    <EmptyHeader>
        <EmptyMedia variant={EmptyMediaVariant::Icon}>{Icon::new(IconName::FolderCode)}</EmptyMedia>
        <EmptyTitle>"No projects yet"</EmptyTitle>
        <EmptyDescription>"Get started by creating your first project."</EmptyDescription>
    </EmptyHeader>
    <EmptyContent>
        <Button>"Create Project"</Button>
    </EmptyContent>
</Empty>
```

---

## Toasts use Toaster

Render `<Toaster />` once in the window root (see [layout.md](./layout.md#window-root)), then add
toasts from any handler. Don't build a floating notification box.

```rust
Toaster::add(
    Toast::new()
        .title("Event created")
        .description("Sunday, December 3 at 9:00 AM")
        .action("Undo", |id, _, cx| Toaster::close(id, cx)),
    cx,
);
Toaster::add(Toast::new().kind(ToastKind::Success).title("Saved"), cx);
```

---

## Use components instead of custom markup

| Instead of | Use |
|---|---|
| A `div` with `border_t_1` | `<Separator />` (`orientation={SeparatorOrientation::Vertical}` in a row) |
| A grey `div` as a placeholder | `<Skeleton h_4 w={relative(0.5)} />` |
| A rounded `div` with a colored background around a word | `<Badge variant={BadgeVariant::Secondary}>` |
| A row of icon, title, description and button | `Item` with `ItemMedia`, `ItemContent` (`ItemTitle`, `ItemDescription`), `ItemActions` |
| A `div` showing a shortcut | `<Kbd>"⌘K"</Kbd>`, `KbdGroup` for a chord |
| A hand-made progress bar | `<Progress value={66.} />` |
| A rotating icon | `<Spinner />` |
| A show / hide section | `Collapsible` or `Accordion` |
| Joined buttons with manual borders | `ButtonGroup` |
