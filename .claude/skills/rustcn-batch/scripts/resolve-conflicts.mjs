#!/usr/bin/env node
// Resolves the conflicts of a cherry-picked port in the lists that every port extends. For
// each list it starts from our side of the file, takes the items of both sides, sorts them and
// writes the list again: the `mod` lists, the `pub use` and `prelude` of lib.rs, `icons!`,
// the example list of the demo and `SOURCES` with its length. Then it runs `cargo fmt`.
// It prints the files it could not resolve; resolve those by hand.
// Usage: node resolve-conflicts.mjs   (from the repository root, during a cherry-pick)
import { execSync } from "node:child_process";
import { writeFileSync } from "node:fs";

const run = (command) => execSync(command, { encoding: "utf8" });
const side = (stage, path) => run(`git show :${stage}:${path}`);
const unique = (items) => [...new Set(items)];

/** Rewrites the contiguous run of lines matching `pattern` in `ours` with the lines of both sides. */
function mergeLines(ours, theirs, pattern, key = (line) => line) {
  const lines = ours.split("\n");
  const first = lines.findIndex((line) => pattern.test(line));
  if (first < 0) return ours;
  let last = first;
  while (last + 1 < lines.length && pattern.test(lines[last + 1])) last++;
  const items = unique([...lines, ...theirs.split("\n")].filter((line) => pattern.test(line)));
  items.sort((a, b) => (key(a) < key(b) ? -1 : key(a) > key(b) ? 1 : 0));
  lines.splice(first, last - first + 1, ...items);
  return lines.join("\n");
}

function mergeLib(ours, theirs) {
  const uses = (text) => [...text.matchAll(/^pub use components::\w+::(?:\{[^}]*\}|\w+);$/gms)].map((m) => m[0]);
  const prelude = (text) => text.match(/pub use crate::\{([^}]*)\};/)[1].split(/[,\s]+/).filter(Boolean);
  const statements = unique([...uses(ours), ...uses(theirs)]).sort();
  const names = unique([...prelude(ours), ...prelude(theirs)]).sort();
  const firstUse = ours.search(/^pub use components::/m);
  const lastUse = uses(ours).at(-1);
  const afterUses = ours.indexOf(lastUse) + lastUse.length;
  const merged = ours.slice(0, firstUse) + statements.join("\n") + ours.slice(afterUses);
  return merged.replace(/pub use crate::\{[^}]*\};/, `pub use crate::{${names.join(", ")}};`);
}

const byGroup = (a, b) => Number(a.startsWith("ai-")) - Number(b.startsWith("ai-")) || a.localeCompare(b);

function rebuildSources(ours, theirs) {
  const names = (text) => {
    const start = text.indexOf("const SOURCES");
    return [...text.slice(start, text.indexOf("\n];", start)).matchAll(/"([a-z0-9-]+)"/g)].map((m) => m[1]);
  };
  const sections = ["introduction", "components"];
  const pages = [...sections, ...unique([...names(ours), ...names(theirs)]).filter((n) => !sections.includes(n)).sort(byGroup)];
  const start = ours.indexOf("const SOURCES");
  const end = ours.indexOf("\n];", start) + 3;
  const list = pages.map((name) => `    "${name}"`).join(",\n");
  return `${ours.slice(0, start)}const SOURCES: [(&str, &str); ${pages.length}] = pages![\n${list}\n];${ours.slice(end)}`;
}

const oneLine = (text) =>
  text.replace(/^        ((?:element|view)_example!)\(\n\s+([^\n]+),\n\s+([^\n]+?),?\n        \),$/gm, "        $1($2, $3),");
const exampleKey = (line) => line.trim().replace(/^(element_example!|view_example!)\(/, "");
const handlers = {
  "crates/rustcn/src/lib.rs": mergeLib,
  "crates/rustcn/src/components/mod.rs": (o, t) => mergeLines(o, t, /^pub\(crate\) mod \w+;$/),
  "crates/rustcn/tests/interaction/main.rs": (o, t) => mergeLines(o, t, /^mod (?!support;)\w+;$/),
  "crates/rustcn/src/icon.rs": (o, t) => mergeLines(o, t, /^    \w+ => "[^"]+",$/),
  "examples/demo/src/examples/mod.rs": (o, t) =>
    mergeLines(mergeLines(oneLine(o), t, /^mod \w+;$/), oneLine(t), /^        (element|view)_example!\(.*\),$/, exampleKey),
  "examples/demo/src/pages.rs": rebuildSources,
};

const conflicted = run("git diff --name-only --diff-filter=U").split("\n").filter(Boolean);
const unresolved = [];
for (const path of conflicted) {
  const handler = handlers[path];
  if (!handler) {
    unresolved.push(path);
    continue;
  }
  writeFileSync(path, handler(side(2, path), side(3, path)));
}
run("cargo fmt");
console.log(`resolved: ${conflicted.filter((path) => !unresolved.includes(path)).join(", ") || "none"}`);
if (unresolved.length) console.log(`resolve by hand: ${unresolved.join(", ")}`);
