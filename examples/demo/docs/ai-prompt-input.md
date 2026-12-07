---
title: Prompt Input
description: A message field with attachments and a send button.
group: ai-elements
---

<ComponentPreview name="prompt_input_demo" compact />

Prompt Input is the field the person types into to message the agent. It is an `InputGroup` with a textarea, an attach button, two `DropdownMenu` menus for the model and the effort, and a send button. Attached files show as `Attachment` chips above the text.

## Usage

```rust
use rustcn::{ButtonVariant, Icon, IconName, InputGroup, InputGroupAddon, InputGroupAddonAlign, InputGroupButton, InputGroupButtonSize, InputGroupTextarea};
```

```rust
markup! {
    <InputGroup>
        <InputGroupTextarea
            state={&self.text}
            placeholder="Ask the agent to change your code..."
            submit_on_enter={true}
            p_3
        />
        <InputGroupAddon align={InputGroupAddonAlign::BlockEnd}>
            <InputGroupButton
                size={InputGroupButtonSize::IconSmall}
                variant={ButtonVariant::Outline}
                rounded_full
            >
                {Icon::new(IconName::Plus)}
            </InputGroupButton>
            <InputGroupButton
                size={InputGroupButtonSize::IconSmall}
                variant={ButtonVariant::Primary}
                ml_auto
                rounded_full
                disabled={!can_send}
            >
                {Icon::new(IconName::ArrowUp)}
            </InputGroupButton>
        </InputGroupAddon>
    </InputGroup>
}
```

## Attachments

The attach button opens the file dialog of the system with `cx.prompt_for_paths`. Show each file as an `Attachment` with `size={AttachmentSize::Small}` in an addon with `align={InputGroupAddonAlign::BlockStart}`, with an `AttachmentAction` to remove it.

## Model and Effort

Put the two `DropdownMenu` menus in the `BlockEnd` addon, between the attach and send buttons. Drop `ml_auto` from the send button and wrap the first menu in a `div` with `flex_1 flex justify_end`, so both menus sit next to the send button. Give each `DropdownMenuRadioItem` `close_on_click={true}` to close the menu when a value is chosen.

## Keyboard

Enter sends the message. Shift+Enter adds a new line.

```rust
InputGroupTextarea::new().state(&text).submit_on_enter(true)

cx.subscribe(&text, |this, _, event, cx| {
    if *event == TextareaEvent::Submit {
        this.submit(cx)
    }
})
.detach();
```

## API Reference

Prompt Input is built with `InputGroup`, `Attachment` and `DropdownMenu`; see their pages for every attribute. This page uses two attributes: `InputGroupTextarea::submit_on_enter` (Input Group page) and `DropdownMenuRadioItem::close_on_click` (Dropdown Menu page).
