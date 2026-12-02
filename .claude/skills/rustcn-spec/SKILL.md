---
name: rustcn-spec
description: Write the porting spec of one shadcn/ui component or AI element into a GitHub issue. The spec lists every part, variant, size, state, behavior and example of the component, and maps each one to a rustcn API, a demo example and a test. Use when the user gives an issue number and a shadcn docs link, or asks to spec, describe or write the issue for a rustcn component.
argument-hint: <issue-number> [shadcn-url]
---

# rustcn-spec

You write a spec that another agent can implement without reading shadcn again. You do not
write Rust code. Your only outputs are `target/rustcn-spec/<component>/spec.md` and the issue
body.

Arguments: `$ARGUMENTS`

## 1. Find the inputs

1. The issue number is the first number in the arguments. If there is none, ask the user
   for it.
2. Read the issue: `gh issue view <number> --json title,body,state`.
   Then read its deferred notes, left by the specs of components that were ported earlier:
   `gh issue view <number> --json comments --jq '.comments[] | select(.body | startswith("<!-- rustcn-deferred")) | .body'`.
   Each row is an item of another component that waits for this component.
3. The URL is the `https://ui.shadcn.com/docs/components/...` or
   `https://ui.shadcn.com/docs/ai-elements/...` link in the arguments. If there is none, take
   the name from the issue title ("Port Button Group component" becomes `button-group`) and
   use `https://ui.shadcn.com/docs/components/base/<component>`. When the title ends in
   "AI element", use `https://ui.shadcn.com/docs/ai-elements/base/<element>`.
4. If the issue title ends in "AI element", also follow the section "AI elements" at the
   end of this file. In every path of this skill, `<component>` is then `ai-<element>`
   (`target/rustcn-spec/ai-plan/`), so that an AI element and a component with the same
   name (Message) do not share files.
5. If the issue body is not empty, show it to the user and ask whether to replace it. Stop
   if they say no.

## 2. Download the sources

Run this from the repository root. It takes the URL or the component name:

```sh
.claude/skills/rustcn-spec/scripts/fetch-shadcn.sh <url>
```

It writes these files to `target/rustcn-spec/<component>/` and prints an inventory:

| File | What it contains |
|---|---|
| `page.mdx` | The docs page: sections, texts, the examples in order, the API reference. |
| `component.tsx` | The component: its parts (exported functions), `cva` variants and sizes, props. |
| `styles.css` | The nova style rules (`.cn-<component>-*`): the real Tailwind classes. |
| `examples/*.tsx` | One file per example on the page. RTL examples are skipped. |

If it fails, show the error to the user and stop.

## 3. Read

Read every downloaded file completely. Then read:

- `crates/rustcn/AGENTS.md`: the API mapping, the styles table, the test kinds.
- `crates/rustcn/src/components/<component>.rs` if it exists (`-` becomes `_`), and `src/lib.rs`.
- `crates/rustcn/src/theme.rs`: the token names.
- `examples/demo/docs/<component>.md` if it exists.

Then list the issues once, to find the issue of any component that is not ported yet. The
ported components are the ones exported in `crates/rustcn/src/lib.rs`.

```sh
gh issue list --state all --limit 200 --json number,title
```

## 4. Extract

Make a list of every item below. Look in every place listed. Do not skip an item because it
looks small.

| Item | Where to look |
|---|---|
| Parts | `export { ... }` in `component.tsx` |
| Variants and sizes, with their default | `cva(...)` `variants` and `defaultVariants` in `component.tsx`, and the matching `.cn-*-variant-*` and `.cn-*-size-*` rules |
| Base styles of each part | The `.cn-*` rule of each part in `styles.css` and the class strings in `component.tsx` |
| States | Prefixes in the classes: `hover:`, `active:`, `disabled:`, `data-disabled`, `data-checked`, `data-open`, `aria-invalid:`, `aria-expanded`, `focus-visible:` |
| Behaviors | Props and handlers: `onClick`, `on*Change`, `value`, `checked`, `open`, `defaultValue`, keyboard handling |
| Props of each part | The function parameters and the API reference tables in `page.mdx`. If the API reference only links to Base UI, use the props in `component.tsx` and the props that the examples use. Do not fetch base-ui.com. |
| Dependencies | `import ... from "@/registry/bases/base/ui/..."` in `component.tsx` and the imports of each example |
| Examples | Every `examples/*.tsx`: which parts, props and states it uses, its texts, its width class |
| Page sections | Every `##` heading of `page.mdx` and its text. They go to the Demo page table, not to Cases. |

## 5. Decide

Put every item from step 4 in exactly one of two lists:

- **Cases**: what rustcn will support.
- **Out of scope**: what it will not support, with one reason from this list:
  - "Skipped by AGENTS.md" (the Installation and RTL sections, RTL examples)
  - "Needs <Component>, which is not ported (#<issue>)"
  - "Animations are not ported" (`animate-*`, `transition-*`, `duration-*`)
  - "Not focusable in rustcn" (`focus-visible:` on an element without a focus handle)
  - "No GPUI equivalent: <what>" (`after:` and `before:` pseudo-elements, `tabular-nums`)
  - "Not visible and not used by any example" (form props such as `name` and `required`)
  - "Web only" (`role`, `data-slot`, the `render` prop, links, `text-balance`). The
    attributes `aria-*` and `data-*` are web only, but the styles they turn on are visible
    states: `aria-invalid:border-destructive` is a case with an `invalid(bool)` setter.

Rules:

- Map each case to an API with the table "From shadcn to a rustcn API" in
  `crates/rustcn/AGENTS.md`. Write the exact Rust signature.
- Keep the existing API. If a case needs a rename or a removal, mark the case
  **Breaking** and say why.
- An example that uses a value another component does not have (`Button size="xs"` when
  `ButtonSize` has no `ExtraSmall`) uses the closest existing value. Say so in the case.
- An example that uses a component that is not ported:
  - If that component only lays out content (`Field`, `FieldLabel`, `FieldDescription`,
    `FieldGroup`), the example rebuilds the layout with `div`, `Label` and text. Say so
    in the Demo page table.
  - If it adds behavior (`Slider`, `Popover`, `Select`), the example is out of scope.
- Parts that only build the DOM (`ProgressTrack`, `SwitchThumb`) have no public API. The
  parent renders them. Name them as internal in the API section.
- Decide everything. Do not leave a question for the implementer ("check base-ui.com").
  When shadcn does not show a detail, choose the simplest behavior and write it in the case.
- State that only an example has (a timer, a slider that sets a value) is not a case of
  the component. The example shows it; it needs no test.
- Give each case one test. Use the test kinds of `crates/rustcn/AGENTS.md` and name the
  test. Use `visual` only for pure decoration (padding, radius, font weight) that no other
  test can check.
- Give each case the demo example that shows it. Example names are the shadcn names with
  `_`: `alert-action` becomes `alert_action`. Mark an example `view` when it has state:
  a timer, or anything the user can change (checked, text, open). rustcn components are
  controlled, so a switch that toggles is a `view` even when shadcn uses `defaultChecked`.
  Mark it `element` otherwise.
- Each example appears exactly once in the Demo page table: the demo tests fail when an
  example is shown twice. The Composition section has text or a Rust code block, never an
  example.
- Translate every class with the styles table of `crates/rustcn/AGENTS.md`. Write the GPUI
  call, not only the class.
- A deferred item from step 1 is a case of this spec when every other component it needs
  is ported (in `src/lib.rs`) or is this one. Write it like any other case, with an
  example and a test. An example or a section goes back to the page of the other
  component: the example file, `examples/mod.rs` and `docs/<other>.md`, in the section the
  note names. A style or a behavior goes to the file of the other component. If the item
  still needs a component that is not ported, it is out of scope:
  "Needs <Component>, which is not ported (#<issue>)".

## 6. Write the spec

Copy `.claude/skills/rustcn-spec/template.md` to `target/rustcn-spec/<component>/spec.md` and
fill every section. `.claude/skills/rustcn-spec/example-alert.md` is a complete spec: match
its level of detail.

Check before you publish:

- [ ] Every part, variant, size, state and example from step 4 is in Cases or Out of scope.
- [ ] Every case has a shadcn source, a rustcn API, an example and a test.
- [ ] Every example of `page.mdx` is in the Demo page table or in Out of scope, and no
  example is in the Demo page table twice.
- [ ] No case needs something that is out of scope.
- [ ] No case leaves a question open.
- [ ] Every test is possible with the test kinds of `crates/rustcn/AGENTS.md`.
- [ ] The texts are plain markdown: no HTML.
- [ ] Every row of every deferred note on this issue is a case or is out of scope.

## 7. Publish

```sh
gh issue edit <number> --body-file target/rustcn-spec/<component>/spec.md
```

Then leave a note on the issue of every component that an out-of-scope item waits for.
Group the "Needs <Component>, which is not ported (#<issue>)" items by that issue, and
post one comment per issue:

```md
<!-- rustcn-deferred from=#<this issue> -->
Items of <this component> (#<this issue>) that wait for this component:

| Item | Where | Also needs |
|---|---|---|
| The `<example>` example, or the section, text or style | `## <section>` of the <this component> page, or the file | #<issue> <Component>, or - |
```

If that issue already has a comment that starts with the same first line, replace its
body (`gh api -X PATCH repos/{owner}/{repo}/issues/comments/<id> -f body=...`) instead of
posting a new one. A note keeps the item from being lost when this issue is closed: the
spec of the other component reads it (step 1).

Tell the user the issue URL, the number of cases, the out-of-scope items and the notes you
left.

## AI elements

An AI element (`https://ui.shadcn.com/docs/ai-elements/base/<element>`) is not a new
component. Its page shows how to build one part of an AI chat from components that exist
already: "Plan is built with `Trace` with a `TraceCollapsible` for the plan." shadcn has no
`plan.tsx`, and rustcn gets no `Plan` type either. `fetch-shadcn.sh` downloads `page.mdx`
and the examples, and no `component.tsx` or `styles.css`.

Write the spec with the same steps and template, with these differences:

- Step 3: read the rustcn files of the components the page is built with (the
  "built with" sentence and the `ComponentSource` of `page.mdx`), and their demo pages.
- Step 4: there are no parts, variants or styles of its own. Extract the compositions the
  page shows (each example, and each state such as running, done or failed), the
  components and builder methods they use, and the classes of the examples.
- Step 5: a case is one composition, mapped to the rustcn components and their builder
  methods. A case adds an API only when an example needs something those components do
  not have; it then changes that component, with a test of that component, like any
  other case. A case that only composes components is tested by the demo tests: the page
  renders and shows each example once. Name that test "demo tests" in the case.
- Out of scope, with the reason "AI SDK only": the sections `## AI SDK`, `## AI SDK Helper`
  and `## Migrating from AI SDK Elements`, and code that streams or reads AI SDK messages.
- Demo page: `examples/demo/docs/ai-<element>.md` with `group: ai-elements` in its
  frontmatter. Example files keep the shadcn names (`plan-demo` becomes `plan_demo.rs`).
  An `## API Reference` that only points to another component ("See Trace") becomes one
  sentence that names that component; links are not supported.
- Usage: the `use` line imports the components the element is built with.
