---
title: Introduction
description: rustcn is a set of beautifully-designed, accessible components for GPUI. A port of shadcn/ui, written with rsmarkup.
group: sections
---

rustcn ports the components of shadcn/ui to GPUI, the UI framework behind Zed. Every component is a builder: `Component::new()` followed by chainable setters named like JSX attributes.

rsmarkup brings JSX-like markup to GPUI. The `markup!` macro turns markup into the same builder chains you would write by hand, so there is no runtime and no virtual DOM.

## Setup

Call `rustcn::init` once at startup. It installs the light theme and the key bindings used by `AlertDialog`.

```rust
Application::new().run(|cx: &mut App| {
    rustcn::init(cx);
    // open your windows here
});
```

## Usage

Import the preludes of both crates and write markup in your `render` methods.

```rust
use rsmarkup::prelude::*;
use rustcn::prelude::*;
```

```rust
markup! {
    <Button variant={ButtonVariant::Outline}>"Button"</Button>
}
```
