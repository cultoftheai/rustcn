# rustcn_blocks

shadcn/ui blocks (Base UI, nova style) rebuilt with `rustcn`, one block per window. Each block
is a full screen to copy when you build a new one.

## Run a block

```sh
cargo run -p rustcn_blocks -- <block> [light|dark] [width height]
```

`<block>` is the shadcn name of the block (`login-01`). The window content is 1440×900 by
default. An unknown block prints the list of blocks and exits with code 2.

## Add a block

1. Create `src/blocks/<block_with_underscores>/mod.rs` (`login-01` becomes `login_01`). It
   holds a view named like the block in PascalCase (`Login01`):

   ```rust
   pub struct Login01 { /* the state of the block */ }

   impl Login01 {
       pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self { ... }
   }

   impl Render for Login01 { ... }
   ```

   Its root element fills the window: `size_full`. The window root around it already sets the
   background, the text color, the font and `<Toaster />`. Put the helpers and data of the block
   in the same directory, as more files declared in its `mod.rs`.
2. Add one line to `blocks!` in `src/blocks/mod.rs`, in alphabetical order. It declares the
   module and registers the block:

   ```rust
   blocks! {
       "login-01" => login_01::Login01,
       "placeholder" => placeholder::Placeholder,
   }
   ```
3. Run `cargo test -p rustcn_blocks`. It renders every registered block in light and dark mode.

Write the block with the rules of the `rustcn` skill (`skills/rustcn/`).

### Images and logos

The app serves these files of `assets/`, listed in `ASSETS` in `src/assets.rs`, next to the
rustcn icons:

| File | Show it with |
|---|---|
| `images/placeholder.svg` (shadcn's `/placeholder.svg`) | `img("images/placeholder.svg")` |
| `icons/brand/apple.svg`, `google.svg`, `meta.svg` | `svg().path("icons/brand/apple.svg").size_4().text_color(theme.foreground)` |

A brand logo is drawn in its `text_color` only, like an `Icon`. To add a file, copy it to
`assets/` and add its path to `ASSETS`.

## Compare with shadcn

Take both screenshots at the same size and theme, then read them side by side:

```sh
examples/blocks/scripts/screenshot-block.sh login-01 dark /tmp/rustcn-login-01-dark.png
node examples/blocks/scripts/screenshot-shadcn-block.mjs login-01 dark /tmp/shadcn-login-01-dark.png
```

Both take `[width height]` last (1440×900 by default) and work from any worktree.

- `screenshot-block.sh` builds the app, opens the block and captures the window content
  without its title bar, at the scale of the display (2x on Retina). The terminal needs the
  Screen Recording permission, and the window must fit on the screen.
- `screenshot-shadcn-block.mjs` captures `https://ui.shadcn.com/preview/base/<block>` with
  headless Google Chrome at 2x. It loads the "Nova (Base)" preset (`?preset=b2fA`), because the
  preview page shows another style by default, and fails if the page is not in the asked theme.
