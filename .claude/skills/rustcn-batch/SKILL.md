---
name: rustcn-batch
description: Port several shadcn/ui components to rustcn in one run. Takes GitHub issue numbers whose bodies link to the shadcn docs pages, writes the spec of each issue with the rustcn-spec skill in parallel subagents, ports each component with the rustcn-port skill in parallel worktrees, compares every demo page with shadcn on screenshots, and lands the result on one branch with one commit per component. Use when the user gives several issue numbers (or asks to orchestrate, batch or port many rustcn components at once).
argument-hint: <issue-number> [<issue-number> ...]
---

# rustcn-batch

You are the orchestrator. Subagents write the specs and port the components. You prepare
what they share, check their work, integrate it, and verify the result. Work through the
steps in order.

Arguments: `$ARGUMENTS`

Files of this skill:

| File | What it is |
|---|---|
| `prompts/spec.md` | The prompt of a spec subagent. Fill the `{{...}}` placeholders. |
| `prompts/port.md` | The prompt of a port subagent. Fill the `{{...}}` placeholders. |
| `scripts/screenshot-shadcn.mjs` | Screenshots a shadcn Base UI docs page with headless Chrome, one PNG per section. Run it with `node`. |
| `scripts/screenshot-demo.sh` | Screenshots a page of the demo app, scrolled to a section. |
| `scripts/window-id.swift` | Used by `screenshot-demo.sh` to find the demo window. |
| `scripts/resolve-conflicts.mjs` | Resolves the conflicts of a cherry-pick in the shared lists. Run it with `node`. |

## 1. Read the issues

1. The issue numbers are all the numbers in the arguments. If there is none, ask the user.
2. Read each issue: `gh issue view <n> --json title,body,state`.
3. Find the component of each issue: the `https://ui.shadcn.com/docs/components/base/<slug>`
   link in the body, else the title ("Port Button Group component" is `button-group`).
   The module name is the slug with `_` (`button_group`). An AI element (the title ends in
   "AI element", or the link is `https://ui.shadcn.com/docs/ai-elements/base/<element>`)
   has the slug `ai-<element>` (`ai-plan`), so it never shares a worktree, branch or page
   with a component of the same name. Its URL is the `ai-elements` link.
4. Sort the issues by the state of their body:
   - Only the link (or empty): it needs a spec. Running this skill approves replacing
     the body; do not ask again.
   - It has a `## Cases` section: the spec exists. Do not write it again.
   - Any other text: ask the user once, for all such issues, whether to replace it.
   - The issue is closed: leave it out and tell the user.
   - The component is already exported in `crates/rustcn/src/lib.rs`: ask the user
     whether to port it again.

## 2. Prepare

1. `git status` must be clean. Create the batch branch from the current commit:
   `git checkout -b rustcn-port-<n1>-<n2>-...`. Never push. Never commit on `main`. If the
   user asked for another git flow, follow theirs.
2. Download the sources of every component:
   `.claude/skills/rustcn-spec/scripts/fetch-shadcn.sh <slug>`.
3. Find the dependencies inside the batch: an example or `component.tsx` of A that imports
   `ui/<slug of B>` needs B. Put the components in waves: wave 1 needs no other component
   of the batch, wave 2 needs only components of wave 1, and so on. Most batches are one
   wave.
4. Images. List the image URLs of all examples:
   `grep -rhoE 'https://[^"]+' target/rustcn-spec/*/examples/*.tsx | grep -E 'png|jpg|jpeg|webp|unsplash|avatar.vercel|github.com/[^/"]+\.png'`.
   For every URL that `IMAGES` in `examples/demo/src/assets.rs` does not have yet:
   download it to `examples/demo/assets/images/` with `curl -sSL`, check its real type
   with `file` and give it the matching extension, shrink avatars to 128px
   (`sips -Z 128`), and add it to `IMAGES` (and the array length). Keep the URL to local
   path table: the prompts need it. Run `cargo test -p rsmarkup_demo assets` and commit:
   "Add the images of the <components> examples to the demo".
5. Theme. Compare the colors of `crates/rustcn/src/theme.rs` with `:root` and `.dark` in
   `apps/v4/app/globals.css` (`gh api repos/shadcn-ui/ui/contents/apps/v4/app/globals.css
   -H "Accept: application/vnd.github.raw"`), converted from oklch to hsl, and the radii
   with `--radius`. If a value differs, tell the user and, with their approval, fix it in
   its own commit before the specs. The ports compare their pages with shadcn, so a wrong
   token shows up as a wrong color on every page.
6. Screenshots. Run
   `.claude/skills/rustcn-batch/scripts/screenshot-demo.sh alert light <scratchpad>/check.png`
   and read the image. If it fails with "could not create image", macOS has no Screen
   Recording permission for the terminal app. Find the app (`ps -o comm= -p <ppid>` up the
   chain) and ask the user to enable it in System Settings, Privacy & Security, Screen &
   System Audio Recording, without quitting the app. Test again. If it still fails, the
   port agents skip the demo screenshots: remove the demo part from their prompt and tell
   the user at the end. `screenshot-shadcn.mjs` needs Google Chrome and `node` only.

## 3. Write the specs

Start one `general-purpose` subagent per issue that needs a spec, all in the same message
so they run in parallel. They only write `target/rustcn-spec/<slug>/` and the issue body,
so they share the main working tree. The prompt is `prompts/spec.md` with:

| Placeholder | Value |
|---|---|
| `{{issue}}`, `{{slug}}`, `{{module}}` | The issue number, the slug, the module name |
| `{{url}}` | The shadcn page: `https://ui.shadcn.com/docs/components/base/<slug>` or, for an AI element, `https://ui.shadcn.com/docs/ai-elements/base/<element>` |
| `{{repo}}` | The repository root |
| `{{branch}}` | The batch branch |
| `{{wave}}` | The wave of this component |
| `{{images}}` | The table "URL in the shadcn example \| Local path" from step 2.4 |
| `{{batch}}` | A table "Issue \| Component \| Slug \| Wave" of the whole batch |

When all have finished, review every spec (`gh issue view <n> --json body`):

- [ ] Every example of `target/rustcn-spec/<slug>/page.mdx` (except RTL) is in the Demo page
  table or in Out of scope, once.
- [ ] Every new color is a v4 token from `apps/v4/app/globals.css`, with the light and dark
  values. No v3 HSL value.
- [ ] Every class of `styles.css` and `component.tsx` is in Styles, translated to GPUI.
- [ ] Every image is a local `images/...` path, never a URL.
- [ ] A component of the same or a later wave is out of scope, not used.
- [ ] A deferred note on the issue of a later wave of this batch is a case of that issue's
  spec. The specs run in parallel, so add it by hand if the agent missed it.
- [ ] No case leaves a question open; no case fakes a feature.
- [ ] A separate mechanism is planned as a submodule, like `accordion/panel.rs`.

If a spec fails a check, send the agent the list of problems with `SendMessage` and wait for
the corrected issue. Show the user nothing yet unless an agent asked a question that only
the user can answer (a breaking change, a missing component they may want first).

## 4. Port the components

For each wave, in order:

1. Create one worktree per component of the wave, from the batch branch, and give it a copy
   of the build cache (an APFS clone: fast, and it takes no extra space):

   ```sh
   git worktree add .claude/worktrees/<slug> -b rustcn-port/<slug> <batch-branch>
   cp -cR target .claude/worktrees/<slug>/target
   ```

2. Start one `general-purpose` subagent per component, all in the same message. The
   prompt is `prompts/port.md` with the placeholders of step 3 and:

   | Placeholder | Value |
   |---|---|
   | `{{worktree}}` | The absolute path of the worktree |
   | `{{port_branch}}` | `rustcn-port/<slug>` |
   | `{{title}}` | The component name in Title Case (`Button Group`) |
   | `{{shots}}` | `<scratchpad>/<slug>` |

3. When an agent stops with a question, answer it with `SendMessage` if the spec, the
   AGENTS.md files or the user's instructions answer it. Otherwise ask the user.
4. When all agents of the wave have finished, integrate the wave (step 5) before you start
   the next wave: its worktrees must start from the integrated branch.

## 5. Integrate

On the batch branch, for each component of the wave in alphabetical order:

1. Review the commit before you take it: `git -C .claude/worktrees/<slug> show --stat HEAD`
   and read the diff. Check it against the spec and `crates/rustcn/AGENTS.md`: the file
   layout, no comments in function bodies, no `unwrap` or `#[allow]`, colors from
   `cx.theme()`, one example file per shadcn example, the page in `SOURCES`. Send problems
   back to the agent and wait for a new commit.
2. `git cherry-pick rustcn-port/<slug>`.
3. Conflicts are expected in the shared lists: `components/mod.rs`, `lib.rs` and its
   `prelude`, `icon.rs` (`icons!`), `tests/interaction/main.rs`, `examples/mod.rs` (`mod`
   lines and `all()`), `pages.rs` (`SOURCES` and its length). Run
   `node .claude/skills/rustcn-batch/scripts/resolve-conflicts.mjs`: it keeps the lines of
   both sides, sorts the lists and fixes the length of `SOURCES`. Read the result with
   `git diff HEAD`. A file it lists under "resolve by hand", or a conflict outside these
   lists (`theme.rs`, a shared helper): read both sides and keep both changes; ask the user
   if they contradict. Then `git add crates examples` and
   `git -c core.editor=true cherry-pick --continue`.
4. Run the checks after each pick, so a broken pick is found at once:

   ```sh
   cargo fmt --check
   cargo clippy -p rustcn -p rsmarkup_demo --all-targets
   cargo test -p rustcn -p rsmarkup_demo
   ```

   Fix a failure in a separate commit ("Fix ... after merging <component>"), or amend the
   pick if it is a conflict resolution.

## 6. Verify the whole batch

1. The checks of step 5.4 pass without warnings. The future-incompat notice about `block`
   and `proc-macro-error2` is not a warning of this code.
2. Every page renders: take one light and one dark screenshot of the top of every new page
   with `screenshot-demo.sh` and read them. Compare them with the screenshots of the port
   agents and with `screenshot-shadcn.mjs`. Check the colors in both themes first: they are
   the most frequent mistake.
3. `git log --oneline <start>..HEAD` shows the image commit (if any) and one commit per
   component.

## 7. Clean up

```sh
git worktree remove .claude/worktrees/<slug>
git branch -D rustcn-port/<slug>
```

Remove a worktree only after its commit is on the batch branch. If `git worktree remove`
refuses because of changes, look at them first.

## 8. Report

Give the user:

- One line per issue: the component, the number of cases done, the out-of-scope items.
- The decisions that the agents or you made and the user should check.
- The visual differences that remain, with the reason and the screenshot paths.
- The result of the checks.
- The branch name and `git log --oneline` of the batch. Nothing is pushed.
