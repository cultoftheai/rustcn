# Forms and Inputs

## Contents

- Forms use FieldGroup + Field
- FieldSeparator inside a card
- Choosing form controls
- Labels focus their control
- Validation and disabled states
- FieldSet + FieldLegend for related fields
- InputGroup uses its own parts
- Option sets use ToggleGroup
- Choice cards

---

## Forms use FieldGroup + Field

A `Field` is one control with its label, description and error. A `FieldGroup` is a column of
fields with the right gaps. Never lay a form out with a `div`, a `Label` and margins.

**Incorrect:**

```rust
<div flex flex_col gap_4>
    <div flex flex_col gap_2>
        <Label>"Email"</Label>
        <Input state={&self.email} />
    </div>
</div>
```

**Correct:**

```rust
<FieldGroup>
    <Field>
        <FieldLabel>"Email"</FieldLabel>
        <Input state={&self.email} placeholder="m@example.com" />
        <FieldDescription>"We'll never share your email."</FieldDescription>
    </Field>
    <Field>
        <FieldLabel>"Password"</FieldLabel>
        <Input state={&self.password} input_type={InputType::Password} />
    </Field>
    <Field orientation={FieldOrientation::Horizontal}>
        <Button>"Submit"</Button>
        <Button variant={ButtonVariant::Outline}>"Cancel"</Button>
    </Field>
</FieldGroup>
```

- `orientation={FieldOrientation::Horizontal}` puts the label beside the control: settings
  rows, checkboxes, switches, button rows.
- A horizontal field with a label and a description wraps them in `FieldContent`.
- `FieldSeparator` divides sections of one form; `<FieldSeparator>"Or continue with"</FieldSeparator>`
  adds a centered label. Inside a card, add `content_background={theme.card}`.
- Fields side by side: `<div flex gap_4>` with `flex_1 min_w_0` on each `Field`.

---

## FieldSeparator inside a card

The label of a `FieldSeparator` sits on the page background, which hides the line behind it.
Inside a `Card` the two colors differ (in dark mode), so the label shows on a box of the
wrong color. Give it the card color.

**Incorrect:**

```rust
<Card>
    <CardContent>
        <FieldGroup>
            <Field>
                <Button variant={ButtonVariant::Outline}>"Login with Google"</Button>
            </Field>
            <FieldSeparator>"Or continue with"</FieldSeparator>
        </FieldGroup>
    </CardContent>
</Card>
```

**Correct:**

```rust
<Card>
    <CardContent>
        <FieldGroup>
            <Field>
                <Button variant={ButtonVariant::Outline}>"Login with Google"</Button>
            </Field>
            <FieldSeparator content_background={theme.card}>"Or continue with"</FieldSeparator>
        </FieldGroup>
    </CardContent>
</Card>
```

---

## Choosing form controls

| Need | Control |
|---|---|
| Short text | `Input` (`input_type={InputType::Password}` for secrets) |
| Long text | `Textarea` |
| Text with icons, buttons or a prefix | `InputGroup` |
| One of many predefined options | `Select` |
| Searchable or multiple options | `Combobox` |
| Native-feeling small select | `NativeSelect` |
| One of a few options, all visible | `RadioGroup` |
| 2–7 options as buttons | `ToggleGroup` |
| A boolean in a form | `Checkbox` |
| A boolean setting that applies at once | `Switch` |
| A number in a range | `Slider` |
| A one-time code | `InputOtp` |
| A date | `Popover` + `Calendar` |

---

## Labels focus their control

`FieldLabel` is not linked to its control by itself. Give it an `on_click` that focuses the
input or toggles the checkbox, like `htmlFor`.

```rust
let email = self.email.clone();
markup! {
    <Field>
        <FieldLabel on_click={move |_, window, cx| window.focus(&email.focus_handle(cx))}>
            "Email"
        </FieldLabel>
        <Input state={&self.email} />
    </Field>
}
```

`focus_handle` comes from `gpui::Focusable`; import it.

---

## Validation and disabled states

Set the state on the `Field` (it colors the label and description) and on the control (it
colors the border and ring). Add a `FieldError` only when there is an error.

```rust
<Field invalid={self.email_error.is_some()}>
    <FieldLabel>"Email"</FieldLabel>
    <Input state={&self.email} invalid={self.email_error.is_some()} />
    if let Some(error) = &self.email_error {
        <FieldError>{error.clone()}</FieldError>
    }
</Field>

<Field disabled=true>
    <FieldLabel>"Email"</FieldLabel>
    <Input state={&self.email} disabled=true />
</Field>
```

`invalid` and `disabled` work on `Input`, `Textarea`, `InputGroupInput`, `SelectTrigger`
(`invalid`), `Checkbox`, `RadioGroupItem`, `Switch`, `NativeSelect`, `Combobox` inputs and
`InputOtpSlot`.

---

## FieldSet + FieldLegend for related fields

Related checkboxes, radios, switches or a section of a long form go in a `FieldSet`, not a
`div` with a heading.

```rust
<FieldSet>
    <FieldLegend variant={FieldLegendVariant::Label}>"Notifications"</FieldLegend>
    <FieldDescription>"Select all that apply."</FieldDescription>
    <FieldGroup gap_3>
        <Field orientation={FieldOrientation::Horizontal}>
            <Checkbox checked={self.email_alerts} on_change={...} />
            <FieldLabel font_weight={FontWeight::NORMAL}>"Email"</FieldLabel>
        </Field>
        <Field orientation={FieldOrientation::Horizontal}>
            <Checkbox checked={self.push_alerts} on_change={...} />
            <FieldLabel font_weight={FontWeight::NORMAL}>"Push notifications"</FieldLabel>
        </Field>
    </FieldGroup>
</FieldSet>
```

---

## InputGroup uses its own parts

Inside an `InputGroup`, the text control is `InputGroupInput` or `InputGroupTextarea`, buttons
are `InputGroupButton`, text and icons go in `InputGroupAddon`. Never place a `Button` over an
`Input` with `absolute`.

**Incorrect:**

```rust
<div relative>
    <Input state={&self.query} pr_10 />
    <Button absolute right_0 top_0 size={ButtonSize::Icon}>{Icon::new(IconName::Search)}</Button>
</div>
```

**Correct:**

```rust
<InputGroup>
    <InputGroupInput state={&self.query} placeholder="Search..." />
    <InputGroupAddon>{Icon::new(IconName::Search)}</InputGroupAddon>
    <InputGroupAddon align={InputGroupAddonAlign::InlineEnd}>
        <InputGroupButton size={InputGroupButtonSize::IconExtraSmall} on_click={...}>
            {Icon::new(IconName::X)}
        </InputGroupButton>
    </InputGroupAddon>
</InputGroup>
```

`InputGroupAddonAlign`: `InlineStart` (default), `InlineEnd`, `BlockStart` (a toolbar above a
textarea), `BlockEnd` (a toolbar below it).

---

## Option sets use ToggleGroup

**Incorrect:**

```rust
<div flex gap_2>
    for (ix, option) in ["Daily", "Weekly", "Monthly"].into_iter().enumerate() {
        <Button
            id={("period", ix)}
            variant={if self.period == ix { ButtonVariant::Primary } else { ButtonVariant::Outline }}
            on_click={...}
        >
            {option}
        </Button>
    }
</div>
```

**Correct:**

```rust
<ToggleGroup
    variant={ToggleVariant::Outline}
    value={vec![self.period.clone()]}
    on_change={move |value: Vec<SharedString>, _, cx| view.update(cx, |this, cx| {
        if let Some(period) = value.into_iter().next() {
            this.period = period;
        }
        cx.notify();
    })}
>
    <ToggleGroupItem value="daily">"Daily"</ToggleGroupItem>
    <ToggleGroupItem value="weekly">"Weekly"</ToggleGroupItem>
    <ToggleGroupItem value="monthly">"Monthly"</ToggleGroupItem>
</ToggleGroup>
```

`multiple=true` allows several pressed items. Icon-only items use `icon={IconName::Bold}`.

---

## Choice cards

A `FieldLabel` that wraps a `Field` becomes a bordered, selectable card. Use it for plan or
option pickers with a `RadioGroupItem`, `Checkbox` or `Switch` inside, and set `checked` on the
label to highlight the selected card. See the `field_choice_card` example of the demo.
