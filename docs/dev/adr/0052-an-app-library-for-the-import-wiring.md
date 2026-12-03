# 0052 – An app library for the import wiring

- Status: accepted
- Implemented: yes
- Date: 2026-12-03

## Context

The import wires its ports twice: `import_ports` in `apps/cli/src/import_command/run.rs`
for `framehive import` and the struct literal in `run_guided` for the guided import. A
GUI (`framehive-gui`) would need a third copy. The names of the environment variables,
the exit codes and the resolution of the home folder are spread over the CLI as well:
the state folder takes `std::env::home_dir()`, the profiles and the trash take `$HOME`.

Architecture §3 lets only apps know concrete adapters, and nothing may depend on an
app, so the wiring cannot live in a module, a service or an adapter (issue #18, #219).

## Decision

### 1. A library crate in the app layer

`apps/import-wiring` (package `import-wiring`, layer `app`) has no binary. It holds:

- `import_ports`, the one function that builds the `ImportPorts` from the real adapters,
  given the file system, the state folder and the free space. The CLI passes its
  file system with the fault-injection point (ADR 0048) when that feature is built.
- an `environment` module with the names of the environment variables the apps read,
  the exit codes of the import, and `home_folder`, the one resolution of the home
  folder.

### 2. An app may depend on an app library

`cargo xtask check-architecture` allows an edge from an `app` crate to an `app` crate
when the target has no `src/main.rs`. Every other edge to an app stays forbidden, and
so does an edge to a binary app.

### 3. One home folder

`home_folder` is `$HOME` when it is an absolute path, else none. The state folder used
`std::env::home_dir()`, which falls back to the password database when `HOME` is unset.
That fallback is dropped, so an unset `HOME` now ends in the same message `set HOME`
that a relative `HOME` already gave. The messages of CLI-008, CLI-009 and CLI-010 do
not change.

## Alternatives considered

- **Move the wiring into `modules/import/import`.** A module would know concrete
  adapters, which §3 forbids. Rejected.
- **Make the GUI depend on `framehive-cli`.** Pulls a binary's code and its clap
  arguments into the GUI. Rejected.
- **Keep two copies.** The status quo; they drift. Rejected.

## Consequences

- A GUI wires the import through the same function as the CLI.
- Architecture §3 gains one exception, to the rule that nothing depends on an app.
- The orchestration (scan, summary, preview) stays in `apps/cli` for now; moving it is a
  later step on top of this crate.
