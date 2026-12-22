<!--
SPDX-FileCopyrightText: 2026 Framehive contributors
SPDX-License-Identifier: GPL-3.0-or-later
-->

# xtask

## Purpose

Repository automation. It enforces the rules in `CLAUDE.md` mechanically, so quality
does not depend on human review. Besides `kernel`, for the module id rules, and `import`, whose
import profile description `schemas` turns into a JSON Schema, and `metadata`, whose
test builders make the seeds of `fuzz`, it uses only the
standard library: it reads `cargo metadata` output with its own small JSON
reader and `dependencies.yaml` with a strict reader for the subset of YAML that file
uses. Both are replaced by the YAML
adapter once ADR 0011 is implemented.
`testdata fetch` calls `curl`, `b3sum` and GNU `tar` from the Nix shell instead of
linking crates for HTTPS, BLAKE3 and Zstandard (ADR 0027).

## Commands

Run them as `cargo xtask <command>`, inside `nix develop`.

| Command | Checks |
|---|---|
| `ci` | Everything, in CI order: format, clippy, the seven checks below, `testdata check`, the spec report, `testdata fetch`, nextest, clippy and nextest of `framehive-cli` with the feature `fault-injection` (ADR 0048), doc tests, `check-reproducible`, `cargo deny` for the main workspace and for `fuzz/`, `reuse lint`. Quiet: one `ok` line per step plus warnings from our own checks, and the full output of the failing step only. Ends with the total time and a warning above the budget of 10 minutes on a developer machine; a new check needs a dropped one |
| `adr-overview` | Every ADR header has `- Implemented: yes \| partly \| no`; prints the table of numbers, titles, status and implementation (architecture §11) |
| `check-files` | Every file Git tracks or would track is UTF-8 text without NUL bytes and at most 256 KiB (ADR 0017); Rust files have at most 400 lines; Markdown outside `docs/dev/adr/` and `CHANGELOG.md` has at most 10 KiB (architecture §7) |
| `check-schemas` | Every JSON Schema in `schemas/` is the one generated from its file type's description (ADR 0032, decision 6), such as `schemas/import-profile-v1.json` from the import profile |
| `schemas` | Not a check: writes the JSON Schemas of the configuration files to `schemas/`; run it after changing a file type's description |
| `check-architecture` | Every crate declares a valid layer; dependencies follow architecture §3; adapters use only their port service; module UIs use only their module and `ui-kit`; crate roots contain `#![forbid(unsafe_code)]` unless `ffi = true`; every crate inherits the workspace lints, or as an FFI adapter repeats them plus its `unsafe` lints; every README has the required sections; no crate re-exports a workspace crate other than `domain`; renamed dependencies are checked under their real crate name; the fuzz workspace is checked as well (its lints are its own) |
| `check-dependencies` | Every external dependency is listed in `dependencies.yaml`, used only by allowed layers and crates, with allowed features (`default` counts as a feature), and pinned in `[workspace.dependencies]`; no unused entries. Checks the main workspace and the fuzz crate in `fuzz/`, which is a workspace of its own (ADR 0037) |
| `check-public-api` | The public API of every `kernel` and `service` crate equals its committed `public-api.txt` (ADR 0038): rustdoc JSON from the stable compiler with `RUSTC_BOOTSTRAP=1` in `target/public-api/`, rendered by `cargo-public-api` without blanket impls; a difference lists the added and removed lines. A changed snapshot needs a `feat`, `fix`, `perf`, `revert` or breaking commit (or pull request title) since the base of `check-spec-trailers`, so release-please lists it in the changelog (ADR 0045); outside CI it only warns |
| `public-api` | Not a check: writes the `public-api.txt` snapshots; run it after an intended API change |
| `check-specs` | Spec headers, IDs, status and fields; origins exist in `docs/dev/requirements/`; dependencies exist (a warning for drafts); unique criteria; no open questions in binding specs; every `/// spec: <ID>.<n>` points to an existing, non-draft criterion and sits on a `#[test]` function (in the attributes and comments right above its `fn`); every criterion of an implemented spec has a test; every `CLI-*` criterion has one under `apps/cli/tests/` or is listed in `- E2e-owed:` |
| `check-spec-trailers` | The diff check of ADR 0010 §4 on the commits since the base (in a pull request `origin/<base>..HEAD`, on `main` only `HEAD`, locally `main..HEAD`; merge commits skipped): a commit that changes a `.rs` file with markers for a spec changes that spec or has `Spec-Unchanged: <reason>`; a commit that changes an `implemented` spec changes a `.rs` file in a crate with markers for it, or has `Spec-Only: <reason>`. When `PULL_REQUEST_TITLE` is set (always in a pull request run in CI, together with `PULL_REQUEST_BODY`), the title and description are also judged as the future squash commit over all changes since the merge base. Without a local `main` it warns and passes; in CI (`CI=true`) a missing base, a shallow clone or, in a pull request run, a missing `PULL_REQUEST_TITLE` fails |
| `check-reproducible` | Linux only, a warning elsewhere (ADR 0007): builds the `framehive` command twice from scratch as `build-release` does, once from the checkout and once from a copy of every file Git tracks or would track in `target/reproducible/source/`, each with its own target directory; the two binaries must be equal byte for byte and must not contain the checkout or Cargo home path. `target/reproducible/` is removed when the check passes and kept for inspection when it fails |
| `build-release` | Not a check: the reproducible release build of the `framehive` command into `target/release-build/`. `SOURCE_DATE_EPOCH` is the commit time of `HEAD`; `--remap-path-prefix` maps the source directory to `/framehive`, the Cargo home to `/cargo` and the target directory to `/target`, passed in `CARGO_ENCODED_RUSTFLAGS` (any `RUSTFLAGS` is dropped). The Nix shell sets `NIX_NO_SELF_RPATH`, so no runpath into the checkout is linked |
| `testdata check` | `testdata.lock` (ADR 0027): the header `framehive-testdata-lock 1`, then one entry per line, `<blake3> <size_bytes> <path> <url>`; 64 lowercase hex digits, a decimal size, a relative path without `.`/`..` (a trailing `/` marks a `.tar.zst` archive), an `https://` URL; no duplicate paths and no path inside an archive directory |
| `testdata fetch` | Not a check: downloads every entry of `testdata.lock` into `.testdata/` or `$FRAMEHIVE_TESTDATA_DIR` (ADR 0017 §3). Each file goes to `<path>.part` first and is kept only if its size and BLAKE3 hash match; a mismatch deletes it and fails, without retries. An archive entry is unpacked with `tar --zstd` into its directory, which is replaced as a whole and gets the stamp `.framehive-testdata-blake3`. Entries already in the cache with the pinned hash are skipped |
| `spec-report` | Not a check: writes `target/spec-report.md`, the overview requirement → spec → criteria → tests with their level (system, integration, unit) and status. `ci` runs it, and CI keeps the file as an artifact |
| `new-module <id>` | Not a check: generates `modules/<id>/<id>` and `modules/<id>/<id>-ui` from `templates/module/` (architecture §4.1, §4.5), adds both to `members` and `[workspace.dependencies]` and refreshes `Cargo.lock` through Cargo. Rejects invalid ids (`kernel::ModuleId`), Rust keywords and names already in the workspace before it writes anything |
| `new-adapter <port> <name>` | Not a check: generates `crates/adapters/<name>` (package `adapter-<name>`, layer `adapter`, `port = "<port>"`) from `templates/adapter/` with a README, a crate root and a placeholder conformance test, adds it to `members` and `[workspace.dependencies]` and refreshes `Cargo.lock` through Cargo. The port `domain` stands for the ports of `domain`, such as `Clock`; the crate then declares no `port`. Rejects invalid names, unknown ports and names already in the workspace before it writes anything |
| `fuzz [--seconds <n>]` | Not a check: coverage-guided fuzzing (ADR 0037), only in `nix develop .#fuzz`. Checks that `fuzz/Cargo.lock` matches, because cargo-fuzz has no `--locked`; writes the seeds, built by `metadata::testing` (JPEG, TIFF and RAF, both byte orders, with and without offset and sub-seconds) for `capture_time` and copied from `crates/adapters/xmp/tests/fixtures/` for `xmp`, and short YAML texts and name templates for `configuration` and `name_template`, into the ignored `fuzz/corpus/<target>/`; then runs each target with `cargo fuzz run` for the given time (default 600 seconds), with a limit of 10 seconds per input. A finding fails the command, and libFuzzer keeps the input in `fuzz/artifacts/<target>/`. The nightly workflow `fuzz.yml` runs it and opens or updates an issue labelled `fuzz` when it is red; it is not part of `ci` |
| `advisories` | Not a check of its own: only `cargo deny check advisories`, for the main workspace and for `fuzz/`, with the same quiet output as `ci`. The nightly workflow `advisories.yml` runs it, because a new advisory appears without any change to the repository (ADR 0018 §7) |
| `ci-failures [<pr>]` | Not a check: prints only what failed in the CI run of a pull request (default: the pull request of the current branch), from the `FAIL` line of `cargo xtask ci` on, or the end of the log for a job that failed before. Needs `gh`, logged in |

## Crate metadata

Each crate declares its place in `Cargo.toml`:

```toml
[package.metadata.framehive]
layer = "adapter"        # domain, kernel, service, module, module-ui, adapter, app, tooling
port = "metadata"        # adapters only: the service crate whose port it implements
ffi = true               # FFI adapters only: allows unsafe code (every block needs // SAFETY:)
```
