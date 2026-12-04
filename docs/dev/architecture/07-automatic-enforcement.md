# 7. Automatic enforcement (fitness functions)

Part of the [architecture](README.md).

| Rule | Check in CI |
|---|---|
| Layers & module isolation (Section 3) | `cargo xtask check-architecture`: reads `cargo metadata` and the `layer` annotations, fails on forbidden edges, also behind a renamed dependency; no crate re-exports a workspace crate except `domain`; the fuzz workspace is checked too |
| Domain has no I/O | The root `clippy.toml` bans `SystemTime::now`, `Instant::now` and `thread::sleep` everywhere. A `clippy.toml` in `crates/domain` and in each module crate (`modules/*/<id>`) repeats them and adds `std::fs`, `std::env`, `std::process` and the file-system methods of `Path` (Clippy reads only the nearest file, so keep the copies in step) + dependency allowlist. Services and adapters may do I/O through their ports |
| No accidental public API changes | `cargo xtask check-public-api`: a `cargo public-api` snapshot (`public-api.txt`) for `kernel` and every service; a change requires an updated snapshot and a `feat`, `fix` or breaking commit for the changelog (ADR 0038, ADR 0045) |
| No `unsafe` outside FFI adapters | `#![forbid(unsafe_code)]` in all other crates, checked by `check-architecture`; a crate that compiles Slint views (`slint = true`) denies it instead, because Slint's generated code uses it; `ui-kit` holds only `.slint` files and keeps the forbid |
| Same lints everywhere | `check-architecture`: every crate sets `[lints] workspace = true`; an FFI adapter or a Slint crate, which cannot inherit `unsafe_code = "forbid"`, repeats the workspace lints exactly plus its three `unsafe` lints |
| Documentation | `#![warn(missing_docs)]` treated as an error in CI; every crate has a README with mandatory sections (checked by `xtask`) |
| Formatting & lints | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` with `clippy::pedantic` (justified exceptions in `clippy.toml`) |
| Dependencies | `cargo xtask check-dependencies` against the allowlist `dependencies.yaml`, including permitted layers; count of transitive dependencies logged; `cargo deny` (licenses, duplicates, advisories, crates.io only); unused dependencies (ADR 0009). Both checks also cover the fuzz crate in `fuzz/`, a workspace of its own (ADR 0037) |
| Size and complexity | `cargo xtask check-files`: at most 400 lines per Rust file; `clippy::too_many_lines`: 60 lines per function. Splitting is mandatory |
| Test isolation | `cargo xtask check-test-isolation`: the CLI tests start the binary only through `Folders::binary`, which clears the environment and points `HOME` and the XDG folders into a temp dir |
| Document size | `cargo xtask check-files`: Markdown files at most 10 KiB (ADRs and `CHANGELOG.md` exempt); longer documents become a directory with one file per section and a `README.md` index |
| Own parsers of untrusted bytes | A deterministic mutation test in every PR; coverage-guided fuzzing every night with `cargo xtask fuzz`, which is not a required check because its result is not deterministic (ADR 0037) |
| Strength of the tests | A nightly mutation-testing report per module with `cargo mutants` and `cargo xtask mutants-report`; a report, not a gate yet (ADR 0053) |
| Specification ↔ tests ↔ code in sync | `cargo xtask check-specs` (ADR 0010) |
| Configuration schema | JSON Schema generated from the typed config, checked for drift; all example configs validate (ADR 0011) |
