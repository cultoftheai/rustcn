# Releasing

How to publish the crates in this workspace to [crates.io](https://crates.io).

## Crates

| Package | Path | Published | Internal dependencies |
|---|---|---|---|
| `rsx_macros` | `crates/rsx_macros` | yes | none |
| `rsx` | `crates/rsx` | yes | `rsx_macros` |
| `rsx_ui` | `crates/rsx_ui` | yes | none |
| `rsx_demo` | `examples/demo` | no (`publish = false`) | `rsx`, `rsx_ui` |

All crates share one version, set in `[workspace.package]` in the root `Cargo.toml`.

## Before the first release

These items block or weaken a publish today. Fix them once.

1. **Crate names.** `rsx` and `rsx-macros` already exist on crates.io under other owners.
   crates.io treats `-` and `_` as the same, so `rsx_macros` is also taken. Rename these
   packages (the `name` in each `Cargo.toml` and the keys in `[workspace.dependencies]`)
   before you publish. `rsx_ui` is free at the time of writing. Check a name with
   `cargo search <name>` or `https://crates.io/crates/<name>`.
2. **Metadata.** Add the shared fields to `[workspace.package]`:

   ```toml
   [workspace.package]
   edition = "2024"
   version = "0.1.0"
   license = "MIT"
   repository = "https://github.com/cultoftheai/rsx"
   rust-version = "1.85"
   ```

   Then in each published crate:

   ```toml
   [package]
   description = "..."
   license.workspace = true
   repository.workspace = true
   rust-version.workspace = true
   readme = "../../README.md"
   ```

   `rsx` and `rsx_macros` do not set `license.workspace = true` yet. No crate has a
   `description`, which crates.io requires. Optional fields: `keywords`, `categories`,
   `documentation`.
3. **License file.** Add a `LICENSE` file with the MIT text at the repo root.
4. **Versions on path dependencies.** crates.io rejects a dependency that has only a `path`.
   Give every internal entry in `[workspace.dependencies]` a `version` too:

   ```toml
   rsx_macros = { path = "crates/rsx_macros", version = "0.1.0" }
   rsx = { path = "crates/rsx", version = "0.1.0" }
   rsx_ui = { path = "crates/rsx_ui", version = "0.1.0" }
   ```

## Prerequisites

1. A crates.io account (log in with GitHub) with a verified email address.
2. An API token from <https://crates.io/settings/tokens> with the `publish-new` and
   `publish-update` scopes. Store it locally:

   ```sh
   cargo login
   ```

3. Ownership. After the first publish, add co-owners so a release does not depend on one person:

   ```sh
   cargo owner --add github:cultoftheai:<team> <crate>
   cargo owner --list <crate>
   ```

## 1. Pre-release checks

Start from an up-to-date `main` with a clean tree:

```sh
git switch main
git pull
git status            # must show nothing to commit
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## 2. Bump the version

Follow [semver](https://semver.org). Before 1.0, a breaking change bumps the minor
version (`0.1.x` to `0.2.0`). Other changes bump the patch version.

1. Change `version` in `[workspace.package]`.
2. Change the `version` of each internal entry in `[workspace.dependencies]` to match.
3. Run `cargo build --workspace` to update `Cargo.lock`.
4. Commit: `git commit -am "Release vX.Y.Z"`.

## 3. Dry run

Check what goes into each package, then do a full dry run:

```sh
cargo package --list -p rsx_macros
cargo package --list -p rsx
cargo package --list -p rsx_ui
cargo publish --workspace --dry-run
```

`cargo publish --workspace --dry-run` builds each package in dependency order and resolves
`rsx_macros` locally. A dry run of `rsx` alone (`-p rsx`) fails until the matching
`rsx_macros` version is on crates.io.

## 4. Publish

**Option A: whole workspace (Cargo 1.90 or later).** Cargo publishes in dependency order,
waits for each crate to appear in the index, and skips `rsx_demo`:

```sh
cargo publish --workspace
```

**Option B: one crate at a time.** Use this order:

```sh
cargo publish -p rsx_macros
cargo publish -p rsx
cargo publish -p rsx_ui
```

`rsx` must come after `rsx_macros`. `rsx_ui` has no internal dependencies and can go at any
point. A published version cannot be overwritten. If a step fails after some crates are out,
fix the problem and publish only the remaining crates.

## 5. Tag and push

All crates share one version, so one tag covers the release:

```sh
git tag -a vX.Y.Z -m "vX.Y.Z"
git push origin main
git push origin vX.Y.Z
```

If the crate versions ever diverge, tag each crate instead, for example
`rsx_ui-vX.Y.Z`.

## 6. GitHub release

```sh
gh release create vX.Y.Z --title "vX.Y.Z" --generate-notes
```

Use `--notes-file <file>` instead of `--generate-notes` to write the notes yourself.

## Yanking a bad release

A yank stops new projects from resolving that version. Existing `Cargo.lock` files that
already pin it still work. A yank does not delete the code.

```sh
cargo yank --version X.Y.Z <crate>
cargo yank --version X.Y.Z --undo <crate>   # reverse it
```

Yank each affected crate. Then fix the problem and publish a new patch version.
