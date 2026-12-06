---
title: File Tree
description: The files the agent changed, as a folder tree.
group: ai-elements
---

<ComponentPreview name="file_tree_demo" compact />

File Tree is the files the agent changed, shown as folders you can open. A folder is a `Collapsible`. A file is a `Button`. For a single file the agent read or edited, use a Tool line instead.

## Usage

Render nodes recursively. Nest each folder's children in its `CollapsibleContent`.

```rust
use rustcn::{
    Button, ButtonSize, ButtonVariant, Collapsible, CollapsibleContent, CollapsibleTrigger, Icon,
    IconName,
};
```

```rust
markup! {
    <Collapsible>
        <CollapsibleTrigger w_full open={open} on_open_change={...}>
            <Button variant={ButtonVariant::Ghost} size={ButtonSize::Small} w_full justify_start>
                {Icon::new(chevron).size_3p5()}
                {Icon::new(IconName::Folder).size_3p5()}
                {name}
            </Button>
        </CollapsibleTrigger>
        <CollapsibleContent open={open}>
            <div ml_4 flex flex_col>
                {..children}
            </div>
        </CollapsibleContent>
    </Collapsible>
}
```

```rust
markup! {
    <Button
        variant={ButtonVariant::Ghost}
        size={ButtonSize::Small}
        w_full
        justify_start
        on_click={...}
    >
        {Icon::new(IconName::File).size_3p5()}
        {name}
    </Button>
}
```

See the File Tree section of the Collapsible page.
