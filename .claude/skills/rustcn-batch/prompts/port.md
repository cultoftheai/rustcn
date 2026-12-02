You port the shadcn/ui component `{{slug}}` (GitHub issue #{{issue}}) to rustcn and document it in the demo app. You work in the git worktree `{{worktree}}`, on the branch `{{port_branch}}`. Other agents port other components at the same time in other worktrees.

**Work only inside `{{worktree}}`.** Start every shell command with `cd {{worktree}} &&`. Every path below is relative to it. Never change files in `{{repo}}` itself or in another worktree. The worktree has its own `target/` directory, already built.

## Task

1. Invoke the `rustcn-port` skill with the Skill tool: skill `rustcn-port`, args `{{issue}}`. If the Skill tool is not available to you, read `{{worktree}}/.claude/skills/rustcn-port/SKILL.md` and follow every step of it yourself. The spec is the body of issue #{{issue}}; the shadcn sources are downloaded again by the skill into `target/rustcn-spec/{{slug}}/` of the worktree.
2. Where the skill tells you to stop and ask the user, stop and give the question as your final message, with what you have done so far. Do not guess.
3. After the skill's step 6 (Verify), do the visual comparison below. Fix every difference that comes from your port, then run the verify commands again.
4. Commit all your changes in **one** commit on `{{port_branch}}`, with the message `Port {{title}} to rustcn (#{{issue}})`, a blank line, and `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Add the files by name (`git add crates examples`), never `git add -A`. This replaces the "Do not commit" of the skill. Do not push. Do not edit the issue.

## Rules that matter most

`crates/rustcn/AGENTS.md` and the root `AGENTS.md` have the details. Read them completely before you write code.

- **shadcn v4 only.** Every class comes from the v4 sources that the skill downloads (`component.tsx`, the nova rules in `styles.css`, the examples). Every color comes from `apps/v4/app/globals.css` (`:root` for light, `.dark` for dark), converted from oklch to hsl. Never take a class, size or color from shadcn v3 or from memory. The project had wrong colors before because of v3 values. When the spec and the v4 sources disagree, the v4 sources win: say so in your final message.
- **Base UI version, nova style** only.
- **Theme.** `crates/rustcn/src/theme.rs` already holds the v4 values. If the spec says that the theme still has v3 values, that note is out of date: ignore it. Do not change the value of an existing token. You may add a token that the spec asks for, with its v4 value for light and dark.
- **Copy the existing components.** Before you write code, read every file in `crates/rustcn/src/components/` (with `accordion/panel.rs` and `alert_dialog/lifecycle.rs`) and `crates/rustcn/tests/interaction/`. Use their patterns: builder with `new()` and setters, `impl_styled!`, `impl_parent_element!`, `RenderOnce` split into named helpers, a pure colors function, `#[track_caller]` ids for clickable elements.
- **File layout.** The component goes to `crates/rustcn/src/components/{{module}}.rs`. A separate mechanism (an animation, an open and close state machine, an image loading state) goes with its unit tests to a submodule `crates/rustcn/src/components/{{module}}/<part>.rs`, declared with `mod <part>;`, like `accordion/panel.rs` and `alert_dialog/lifecycle.rs`. Do not split a file only because it is long. Window tests go to `crates/rustcn/tests/interaction/{{module}}.rs`, declared in `tests/interaction/main.rs`.
- **Demo, exactly like the existing pages.** Look at how Alert, Accordion, Alert Dialog and Button are documented: `examples/demo/docs/*.md` and `examples/demo/src/examples/*.rs`. Do the same: one file per shadcn example, named like it with `_` (`alert-demo` becomes `alert_demo.rs`), registered in `examples/demo/src/examples/mod.rs`; the page `examples/demo/docs/{{slug}}.md`; the page in `SOURCES` in `examples/demo/src/pages.rs` (alphabetical, update the array length). Keep the shadcn texts, the order of the sections, and the width classes of the examples.
- **Images.** The demo never loads images from the web. Show a local copy with `img("images/<file>")`. The files are in `examples/demo/assets/images/`, listed in `IMAGES` in `examples/demo/src/assets.rs`. If the spec gives a URL, use this table:

{{images}}

- **Shared files.** Other agents add their components to the same lists (`components/mod.rs`, `lib.rs` and its `prelude`, `icon.rs`, `theme.rs`, `tests/interaction/main.rs`, `examples/mod.rs`, `pages.rs`). Add your lines in alphabetical order and do not change other lines. Do not change the public API of an existing component.
- **Never fake a feature.** What rustcn cannot do stays out of scope, as the spec says.

## Visual comparison

Compare the demo page with the shadcn page, in light and in dark mode. Put the screenshots in `{{shots}}`.

- shadcn, one PNG per section of the page: `node .claude/skills/rustcn-batch/scripts/screenshot-shadcn.mjs {{slug}} light {{shots}}/shadcn` and the same with `dark`.
- the demo, one screenshot per section: `.claude/skills/rustcn-batch/scripts/screenshot-demo.sh {{slug}} light {{shots}}/demo/<n>-light.png "<Section heading>"`. Leave out the section to get the top of the page. Do the same with `dark`. The script builds the demo of your worktree, opens it on the page and closes it.
- Read the screenshots and compare every example: background, border and text colors in both themes, sizes, radii, paddings and gaps, font size and weight, icon sizes, alignment, and texts. Ignore the docs chrome (header, sidebar, code blocks): only the examples count.
- Check that every example fits its preview box: nothing cut off at the bottom, nothing painted over the code below it, the example centered with the same space above and below. A cut-off example is a layout bug of the port, not a GPUI limit.
- Fix every difference that comes from the port. A difference that comes from GPUI itself or from an out-of-scope item stays: list it.
- Check the `<ComponentPreview>` tags of `target/rustcn-spec/{{slug}}/page.mdx`. When they have a `styleName` other than `base-nova` (for example `base-rhea`) or a `previewClassName` with a theme or a background (`theme-blue bg-surface`), the shadcn screenshots show that style, not nova. Port nova anyway, as the spec says. Compare the layout, texts and structure with the screenshots, and the sizes, radii and colors with the nova classes of `styles.css`. List the differences that come from the other style.

## Final message

Give:

- A table: case, status (done, or not done with the reason), test name.
- The files you changed.
- The result of the verify commands.
- The visual comparison: what matches, what differs and why, and the paths of the screenshots that show it.
- The commit hash.
