You write the porting spec of the shadcn/ui component `{{slug}}` into GitHub issue #{{issue}} of the repository in {{repo}} (git branch `{{branch}}`). Another agent will implement the component from your spec alone, so the spec must be complete and must not leave a question open.

## Task

1. Invoke the `rustcn-spec` skill with the Skill tool: skill `rustcn-spec`, args `{{issue}} {{url}}`. If the Skill tool is not available to you, read `.claude/skills/rustcn-spec/SKILL.md` and follow every step of it yourself.
2. The issue body today is only the link to the shadcn page. The user already approved replacing it: do not ask, publish the spec as the issue body (step 7 of the skill).
3. Do not write Rust code, do not change any file in the repository, do not commit. Your only outputs are `target/rustcn-spec/{{slug}}/spec.md`, the issue body, and the deferred notes of step 7 of the skill on other issues.

## Rules that matter most

The skill, `crates/rustcn/AGENTS.md` and the root `AGENTS.md` have the details. Read them all.

- **shadcn v4 only.** Take every class from the downloaded v4 sources: `component.tsx` (`apps/v4/registry/bases/base/ui/`) and `styles.css` (the nova rules from `apps/v4/registry/styles/style-nova.css`). Take every color from `apps/v4/app/globals.css` (`gh api repos/shadcn-ui/ui/contents/apps/v4/app/globals.css -H "Accept: application/vnd.github.raw"`): `:root` for light, `.dark` for dark. Never take a class, size or color from shadcn v3, from `apps/www`, or from memory (for example old HSL tokens like `hsl(0 62.8% 30.6%)`). The project had wrong colors before because of v3 values. When the spec needs a token that `crates/rustcn/src/theme.rs` does not have, write the token, its v4 oklch value and its hsl conversion for light and dark in the spec.
- **Base UI version, nova style** only. Ignore the Radix UI and React Aria versions.
- **Existing patterns.** Read the existing components before you design the API: every file in `crates/rustcn/src/components/` (with their submodules, for example `accordion/panel.rs` and `alert_dialog/lifecycle.rs`) and their window tests in `crates/rustcn/tests/interaction/`. The spec maps every part to the pattern of these files, with the table "From shadcn to a rustcn API" of `crates/rustcn/AGENTS.md`.
- **File layout.** The component goes to `crates/rustcn/src/components/{{module}}.rs`. If it has a separate mechanism (an animation, an open and close state machine, an image loading state), the spec puts that mechanism with its unit tests in a submodule `crates/rustcn/src/components/{{module}}/<part>.rs`, like `accordion/panel.rs` and `alert_dialog/lifecycle.rs`, and names it. Do not plan a split only because the file is long.
- **Demo.** One example file per shadcn example in `examples/demo/src/examples/`, named like the shadcn example with `_` (`alert-demo` becomes `alert_demo.rs`), and the page `examples/demo/docs/{{slug}}.md`. Read `examples/demo/docs/alert.md`, `examples/demo/docs/accordion.md` and their example files: the new page must look like them. Keep the shadcn texts, the order of the sections and the width classes of the examples.
- **Images.** The demo never loads images from the web. Local copies of every image used by the examples of this batch are in `examples/demo/assets/images/` and served by `examples/demo/src/assets.rs`. An example that shows an image uses the local path with `img("images/<file>")` (or the image setter of the component with that path). Write the local path in the case and in the Demo page table:

{{images}}

- **The other components of this batch.** A component of an earlier wave is ported before this one, so a case may use it. A component of the same or a later wave is not available: treat it as not ported, with its issue number. This component is in wave {{wave}}.

{{batch}}

- **Decide everything.** When shadcn does not show a detail, choose the simplest behavior and write it in the case. Never fake a feature: what rustcn cannot do goes to Out of scope with a reason from the skill.

## Final message

Give: the issue URL, the number of cases, the out-of-scope items with their reasons, and every decision a reviewer should check (closest values used, layouts rebuilt with `div`, new theme tokens with their values, new icons, submodules).
