# Releasing

How to publish the crates in this workspace to [crates.io](https://crates.io).

## Crates

| Package | Path | Published | Internal dependencies |
|---|---|---|---|
| `rsmarkup_macros` | `crates/rsmarkup_macros` | yes | none |
| `rsmarkup` | `crates/rsmarkup` | yes | `rsmarkup_macros` |
| `rustcn` | `crates/rustcn` | yes | none |
| `rsmarkup_demo` | `examples/demo` | no (`publish = false`) | `rsmarkup`, `rustcn` |

All crates share one version, set in `[workspace.package]` in the root `Cargo.toml`.

## Optional metadata

Each published crate sets `description`, `license` and `repository`. These fields are
not set yet and are optional: `rust-version`, `readme`, `keywords`, `categories`,
`documentation`.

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
cargo package --list -p rsmarkup_macros
cargo package --list -p rsmarkup
cargo package --list -p rustcn
cargo publish --workspace --dry-run
```

`cargo publish --workspace --dry-run` builds each package in dependency order and resolves
`rsmarkup_macros` locally. A dry run of `rsmarkup` alone (`-p rsmarkup`) fails until the
matching `rsmarkup_macros` version is on crates.io.

## 4. Publish

**Option A: whole workspace (Cargo 1.90 or later).** Cargo publishes in dependency order,
waits for each crate to appear in the index, and skips `rsmarkup_demo`:

```sh
cargo publish --workspace
```

**Option B: one crate at a time.** Use this order:

```sh
cargo publish -p rsmarkup_macros
cargo publish -p rsmarkup
cargo publish -p rustcn
```

`rsmarkup` must come after `rsmarkup_macros`. `rustcn` has no internal dependencies and can
go at any point. A published version cannot be overwritten. If a step fails after some crates are out,
fix the problem and publish only the remaining crates.

## 5. Tag and push

All crates share one version, so one tag covers the release:

```sh
git tag -a vX.Y.Z -m "vX.Y.Z"
git push origin main
git push origin vX.Y.Z
```

If the crate versions ever diverge, tag each crate instead, for example
`rustcn-vX.Y.Z`.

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
