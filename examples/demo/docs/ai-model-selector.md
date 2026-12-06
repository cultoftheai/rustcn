---
title: Model Selector
description: Two menus. One picks the model the agent runs, the other picks how hard it thinks.
group: ai-elements
---

<ComponentPreview name="model_selector_demo" compact />

Model Selector is built with the `DropdownMenu` and `InputGroup` components.

## Usage

```rust
use rustcn::{
    ButtonVariant, DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuLabel,
    DropdownMenuRadioGroup, DropdownMenuRadioItem, Icon, IconName, InputGroup, InputGroupAddon,
    InputGroupAddonAlign, InputGroupButton, InputGroupButtonSize, InputGroupTextarea,
};
```

```rust
markup! {
    <InputGroup>
        <InputGroupTextarea placeholder="Ask the agent to change your code..." />
        <InputGroupAddon align={InputGroupAddonAlign::BlockEnd}>
            <DropdownMenu
                open={self.model_open}
                on_open_change={...}
                trigger=<InputGroupButton size={InputGroupButtonSize::Small}>
                    "GPT-5"
                    {Icon::new(IconName::ChevronDown)}
                </InputGroupButton>
            >
                <DropdownMenuContent>
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"OpenAI"</DropdownMenuLabel>
                        <DropdownMenuRadioGroup value={self.model.clone()} on_change={...}>
                            <DropdownMenuRadioItem value="gpt-5" close_on_click={true}>
                                "GPT-5"
                            </DropdownMenuRadioItem>
                            <DropdownMenuRadioItem value="gpt-5-mini" close_on_click={true}>
                                "GPT-5 mini"
                            </DropdownMenuRadioItem>
                        </DropdownMenuRadioGroup>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
            <DropdownMenu
                open={self.effort_open}
                on_open_change={...}
                trigger=<InputGroupButton size={InputGroupButtonSize::Small}>
                    "Medium"
                    {Icon::new(IconName::ChevronDown)}
                </InputGroupButton>
            >
                <DropdownMenuContent>
                    <DropdownMenuRadioGroup value={self.effort.clone()} on_change={...}>
                        <DropdownMenuRadioItem value="low" close_on_click={true}>
                            "Low"
                        </DropdownMenuRadioItem>
                        <DropdownMenuRadioItem value="medium" close_on_click={true}>
                            "Medium"
                        </DropdownMenuRadioItem>
                        <DropdownMenuRadioItem value="high" close_on_click={true}>
                            "High"
                        </DropdownMenuRadioItem>
                    </DropdownMenuRadioGroup>
                </DropdownMenuContent>
            </DropdownMenu>
            <InputGroupButton variant={ButtonVariant::Primary} ml_auto>
                {Icon::new(IconName::ArrowUp)}
            </InputGroupButton>
        </InputGroupAddon>
    </InputGroup>
}
```
