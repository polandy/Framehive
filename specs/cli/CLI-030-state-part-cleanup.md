# CLI-030 – Remove orphaned state `.part` files

- Status: implemented
- Module: cli (`apps/cli`)
- Origin: N4
- Depends on: CLI-003

## Purpose

The state file of the guided import is written through a `.part` file. A crash between
the write and the rename leaves that file behind; it must not pile up.

## Behaviour

When the guided import starts, it removes each `guided-import.txt.<n>.part` file next to
the state file. A file that cannot be removed prints a `warning:` line to standard error,
and the dialog goes on.

## Acceptance criteria

### CLI-030.1 – Orphaned `.part` files are removed
- **Given** a state file and a file `guided-import.txt.99.part` next to it
- **When** the guided import starts
- **Then** the `.part` file is removed, no warning is printed, and the state is read as
  before

## Out of scope

- The state file itself: CLI-003.

## History

| Date | Change |
|---|---|
| 2026-12-03 | Initial version and implemented, from the code review of 2026-12-02 |
