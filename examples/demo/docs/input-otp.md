---
title: Input OTP
description: Accessible one-time password component with copy-paste functionality.
---

<ComponentPreview name="input_otp_demo" />

## Usage

```rust
use rustcn::{InputOtp, InputOtpGroup, InputOtpSeparator, InputOtpSlot};
```

```rust
markup! {
    <InputOtp max_length={6}>
        <InputOtpGroup>
            <InputOtpSlot index={0} />
            <InputOtpSlot index={1} />
            <InputOtpSlot index={2} />
        </InputOtpGroup>
        <InputOtpSeparator />
        <InputOtpGroup>
            <InputOtpSlot index={3} />
            <InputOtpSlot index={4} />
            <InputOtpSlot index={5} />
        </InputOtpGroup>
    </InputOtp>
}
```

## Composition

Use the following composition to build an `InputOtp`:

```rust
InputOtp::new()
    .max_length(8)
    .child(InputOtpGroup::new().children((0..3).map(|ix| InputOtpSlot::new().index(ix))))
    .child(InputOtpSeparator::new())
    .child(InputOtpGroup::new().children((3..6).map(|ix| InputOtpSlot::new().index(ix))))
    .child(InputOtpSeparator::new())
    .child(InputOtpGroup::new().children((6..8).map(|ix| InputOtpSlot::new().index(ix))))
```

## Pattern

Use the `pattern` attribute to define a custom pattern for the OTP input.

```rust
markup! {
    <InputOtp max_length={6} pattern={InputOtpPattern::DigitsAndChars}>
        ...
    </InputOtp>
}
```

<ComponentPreview name="input_otp_pattern" />

## Separator

Use the `InputOtpSeparator` component to add a separator between input groups.

<ComponentPreview name="input_otp_separator" />

## Disabled

Use the `disabled` attribute to disable the input.

<ComponentPreview name="input_otp_disabled" />

## Controlled

Pass an `Entity<InputOtpState>` with the `state` attribute to control the value: read it with `value()`, set it with `set_value` and listen to `InputOtpEvent::Change`.

<ComponentPreview name="input_otp_controlled" />

## Invalid

Use the `invalid` attribute on the slots to show an error state.

<ComponentPreview name="input_otp_invalid" />

## Four Digits

A common pattern for PIN codes. This uses the `pattern={InputOtpPattern::Digits}` attribute.

<ComponentPreview name="input_otp_four_digits" />

## Alphanumeric

Use `InputOtpPattern::DigitsAndChars` to accept both letters and numbers.

<ComponentPreview name="input_otp_alphanumeric" />

## Form

<ComponentPreview name="input_otp_form" />

## API Reference

Without `state`, the input keeps its own value. Pass an `Entity<InputOtpState>` created with `cx.new(InputOtpState::new)` to read the value with `value()`, change it with `set_value` and listen to `InputOtpEvent::Change`.

| Attribute | Type | Default |
| --- | --- | --- |
| `InputOtp::id` | `impl Into<ElementId>` | call site |
| `InputOtp::state` | `&Entity<InputOtpState>` | its own state |
| `InputOtp::max_length` | `usize` | `6` |
| `InputOtp::pattern` | `InputOtpPattern::Any \| Digits \| DigitsAndChars` | `Any` |
| `InputOtp::disabled` | `bool` | `false` |
| `InputOtp::child` | `InputOtpGroup \| InputOtpSeparator` | - |
| `InputOtp::children` | `impl IntoIterator<Item = impl Into<InputOtpChild>>` | - |
| `InputOtpGroup::child` | `InputOtpSlot` | - |
| `InputOtpGroup::children` | `impl IntoIterator<Item = InputOtpSlot>` | - |
| `InputOtpSlot::index` | `usize` | `0` |
| `InputOtpSlot::invalid` | `bool` | `false` |
| `InputOtpState::value` | returns `SharedString` | - |
| `InputOtpState::set_value` | `impl Into<SharedString>` | - |
