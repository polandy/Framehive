<!--
SPDX-FileCopyrightText: 2026 Framehive contributors
SPDX-License-Identifier: GPL-3.0-or-later
-->

# metadata-fuzz

Layer: `tooling` (ADR 0037)

## Purpose

Coverage-guided fuzz targets for our own parsers of untrusted bytes, run with
`cargo-fuzz` and LLVM's libFuzzer (ADR 0037). The crate is a workspace of its own with
its own `Cargo.lock`, so the main workspace, `cargo xtask ci` and the release build
never build libFuzzer. `cargo xtask check-dependencies`, `check-files` and `cargo deny`
still check it, and `cargo xtask ci` fails when the lock is stale.

| Target | Input goes to |
|---|---|
| `capture_time` | `metadata::capture_time_from_bytes`, the EXIF and video header readers (CORE-005, ADR 0021) |
| `xmp` | `metadata::xmp::parse_xmp` with `adapter-xmp`; an accepted packet must read back the same after `serialize_xmp` (CORE-009, ADR 0039) |
| `configuration` | `config::read` with `adapter-yaml`, for a file type with a key of every kind; an error must point inside the text (CORE-006.22) |
| `name_template` | `naming::NameTemplate::parse`, and an accepted template rendered in both compatibility modes; a rendered path must stay inside the destination (IMPORT-001.21) |
| `counter_file` | `adapter_sequence_counters::parse_counter_file`, the counter file of ADR 0029; a refused text must name a line of the input |
| `mountinfo` | `adapter_mounts::mount_points`, the `/proc/self/mountinfo` reader; a line that is not proc(5) is skipped |

## Running

Only in the fuzz shell, which has a nightly toolchain pinned to a date and
`cargo-fuzz`:

```sh
nix develop .#fuzz -c cargo xtask fuzz --seconds 60
```

`cargo xtask fuzz` writes the seeds into the ignored `fuzz/corpus/<target>/` and runs
every target; see `xtask/README.md`. The workflow `.github/workflows/fuzz.yml` runs it
every night for ten minutes per target and keeps the corpus in the Actions cache.

## Findings

libFuzzer keeps a crashing input in `fuzz/artifacts/<target>/`; the nightly workflow
uploads it with the log. Replay it with `cargo fuzz run <target> <file>`. Each finding
is fixed by a deterministic regression test that builds the bytes in code, never as
a file, and carries the `spec:` marker of the criterion it broke (CORE-005.9 or .12 in
`metadata`, CORE-009 in `adapter-xmp`, CORE-006.22 in `adapter-yaml`, IMPORT-001.21 in
`naming`). The mutation tests in `crates/services/metadata/tests/mutated_files.rs`,
`crates/adapters/xmp/tests/mutated_packets.rs`,
`crates/adapters/yaml/tests/mutated_files.rs` and
`crates/services/naming/tests/mutated_templates.rs` stay the deterministic gate in
every pull request.

## Dependencies

- `adapter-sequence-counters`, `adapter-mounts`, `metadata`,
  `adapter-xmp`, `config`, `adapter-yaml`, `naming` and `domain` (its
  `ManualClock` and `LocalDateTime`)
- `libfuzzer-sys` (ADR 0037), which builds libFuzzer's C++ sources and pulls in
  `arbitrary`; the targets take raw bytes and do not use it
