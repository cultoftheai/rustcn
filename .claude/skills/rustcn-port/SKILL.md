---
name: rustcn-port
description: Implement one shadcn/ui component or AI element in crates/rustcn and document it in the demo app, case by case, from the spec in its GitHub issue. Use when the user gives an issue number or a shadcn docs link and asks to port, implement or build a rustcn component.
argument-hint: <issue-number | shadcn-url>
---

# rustcn-port

You implement every case of a spec, with a test for each, and add the component page to
the demo. Work through the steps in order. Do not skip the checks.

Arguments: `$ARGUMENTS`

## 1. Get the spec

1. If the arguments have an issue number, read the issue:
   `gh issue view <number> --json title,body`.
2. If they only have a URL, find the issue: take the last part of the URL
   (`button-group`), and search
   `gh issue list --search "Port <Title Case Name> in:title" --json number,title`.
   A `/docs/ai-elements/` URL is the issue whose title ends in "AI element".
3. If the issue body has no `## Cases` section, run the `rustcn-spec` skill first with the
   issue number and the URL, then read the issue again.
4. Download the shadcn sources. You need the example code later:
   `.claude/skills/rustcn-spec/scripts/fetch-shadcn.sh <component>`. For an AI element, pass
   `ai-<element>`: its files are in `target/rustcn-spec/ai-<element>/`, and its demo page is
   `examples/demo/docs/ai-<element>.md` (section "AI elements" of the `rustcn-spec` skill).

## 2. Read the rules

Read these files completely before you write code:

- `crates/rustcn/AGENTS.md`: how to write a component and its tests.
- `AGENTS.md` (repository root): how to add the demo page.
- `docs/markup-syntax.md`: the `markup!` syntax, including slots
  (`action=<Button>"Enable"</Button>`).
- The reference files that `crates/rustcn/AGENTS.md` lists for the patterns in the spec.
- `crates/rustcn/src/components/<component>.rs` if it exists, and `crates/rustcn/tests/interaction/` (`support.rs` and the file of the component, if it exists).

## 3. Plan

Write a short plan with one line per case: `C1 -> <file>: <change>; test <name>`.
Stop and ask the user if:

- a case is marked **Breaking**, and the user has not approved it;
- a case needs something that `crates/rustcn/AGENTS.md` lists as out of scope;
- the spec and the shadcn sources disagree.

## 4. Implement the component

1. Write the types and the builder methods of the API section. Declare the module in
   `src/components/mod.rs`. Export the types in `src/lib.rs` and in its `prelude`.
   An AI element has no module of its own: skip this step, and do only the cases that
   change a component it is built with.
2. For each case, in order:
   1. Write the code for the case.
   2. Write its test, with the name from the spec.
   3. Run the test: `cargo test -p rustcn <test_name>`. Fix the code until it passes.
3. Run the crate checks. Fix every warning:

   ```sh
   cargo fmt -p rustcn
   cargo clippy -p rustcn --all-targets
   cargo test -p rustcn
   ```

## 5. Document it in the demo

Follow the root `AGENTS.md`, section "Documenting a component in the demo", steps 2 to 5:
example files, registration in `examples/mod.rs`, the page in `docs/`, and `SOURCES` in
`pages.rs`. The "Demo page" table of the spec gives the sections, texts and examples, in
order.

- Port each example from `target/rustcn-spec/<component>/examples/<name>.tsx`. Keep its
  texts and its width class.
- An example that existed before stays, but update it if the spec changes what it shows.
- The API Reference is one table with the columns Attribute, Type and Default. It has a
  row for every public method of the API section. The `###` sections of shadcn per part
  become rows; `###` headings are not supported.
- Demo examples may use color literals (`rgb(0xfffbeb)`) when the shadcn example uses a
  color that is not a theme token. Component code may not.

## 6. Verify

```sh
cargo fmt
cargo clippy -p rustcn -p rsmarkup_demo --all-targets
cargo test -p rustcn -p rsmarkup_demo
```

All must pass without warnings. The future-incompat notice about the dependencies `block`
and `proc-macro-error2` is not a warning of this code; ignore it. If a demo test fails,
read the message: it names the page and the reason.

Then check each case of the spec against your code and the tests: is it implemented, is
its test there and passing, is its example on the page?

## 7. Report

Give the user:

- A table: case, status (done, or not done with the reason), test name.
- The files you changed.
- The result of the verify commands.
- What to compare by eye: run `cargo run -p rsmarkup_demo`, open the page and compare it
  with the shadcn page in light and dark mode (cmd-shift-t switches the theme).

Do not commit, push or edit the issue unless the user asks.
