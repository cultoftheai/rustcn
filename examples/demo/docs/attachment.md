---
title: Attachment
description: Displays a file or image attachment with media, metadata, upload state, and actions.
---

<ComponentPreview name="attachment_demo" />

The `Attachment` component displays a file or image attachment, its media, name, and metadata, with optional actions and upload state. Use it for files and images in chat composers, message threads, and upload lists.

## Usage

```rust
use rustcn::{Attachment, AttachmentAction, AttachmentMedia, IconName};
```

```rust
markup! {
    <Attachment
        media={AttachmentMedia::Icon(IconName::FileText)}
        title="sales-dashboard.pdf"
        description="PDF · 2.4 MB"
    >
        <AttachmentAction icon={IconName::X} />
    </Attachment>
}
```

## Composition

An `Attachment` takes its media in the `media` attribute, its name in `title` and its metadata in `description`. Its children are `AttachmentAction`s, shown at its end. `on_click` makes the whole card clickable.

Use `AttachmentGroup` to lay out multiple attachments in a scrollable row:

```rust
AttachmentGroup::new().child(
    Attachment::new()
        .media(AttachmentMedia::Icon(IconName::FileText))
        .title("sales-dashboard.pdf")
        .description("PDF · 2.4 MB")
        .child(AttachmentAction::new().icon(IconName::X)),
)
```

## Features

Icon and image media through `AttachmentMedia`. Upload states `Idle`, `Uploading`, `Processing`, `Error` and `Done` with built-in styling. Three sizes and horizontal or vertical orientation. A full-card `on_click` while the actions stay independently clickable. A scrollable `AttachmentGroup`. Custom styling through the style attributes of `Attachment`.

## Image

Set `media={AttachmentMedia::Image(...)}` to show an image. Use `orientation={AttachmentOrientation::Vertical}` to stack the media above the content.

<ComponentPreview name="attachment_image" />

## States

Set `state` to reflect the upload lifecycle. `Uploading` and `Processing` dim an image, and `Error` switches to a destructive treatment.

<ComponentPreview name="attachment_states" />

## Sizes

Use `size` to switch between `AttachmentSize::Default`, `Small`, and `ExtraSmall`.

<ComponentPreview name="attachment_sizes" />

## Group

Wrap attachments in `AttachmentGroup` to lay them out in a horizontally scrollable row.

<ComponentPreview name="attachment_group" />

## Trigger

Set `on_click` to make the whole card open a link or dialog. The actions stay clickable: a click on an action does not reach `on_click`.

```rust
markup! {
    <Attachment
        media={AttachmentMedia::Icon(IconName::FileText)}
        title="research-summary.pdf"
        description="Open preview"
        on_click={move |_, _, cx| cx.open_url("https://example.com/research-summary.pdf")}
    >
        <AttachmentAction icon={IconName::X} />
    </Attachment>
}
```

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `Attachment::id` | `impl Into<ElementId>` | call site |
| `Attachment::state` | `AttachmentState::Idle \| Uploading \| Processing \| Error \| Done` | `Done` |
| `Attachment::size` | `AttachmentSize::Default \| Small \| ExtraSmall` | `Default` |
| `Attachment::orientation` | `AttachmentOrientation::Horizontal \| Vertical` | `Horizontal` |
| `Attachment::media` | `AttachmentMedia::Icon(IconName) \| Image(ImageSource) \| Spinner` | - |
| `Attachment::title` | `impl IntoElement` | - |
| `Attachment::description` | `impl IntoElement` | - |
| `Attachment::on_click` | `impl Fn(&ClickEvent, &mut Window, &mut App) + 'static` | - |
| `Attachment::child` | `AttachmentAction` | - |
| `Attachment::children` | `impl IntoIterator<Item = AttachmentAction>` | - |
| `AttachmentAction::id` | `impl Into<ElementId>` | call site |
| `AttachmentAction::icon` | `IconName` | - |
| `AttachmentAction::variant` | `ButtonVariant` | `Ghost` |
| `AttachmentAction::size` | `ButtonSize` | `IconExtraSmall` |
| `AttachmentAction::on_click` | `impl Fn(&ClickEvent, &mut Window, &mut App) + 'static` | - |
| `AttachmentGroup::id` | `impl Into<ElementId>` | call site |
| `AttachmentGroup::child` | `impl IntoElement` | - |
