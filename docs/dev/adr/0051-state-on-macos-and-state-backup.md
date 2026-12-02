# 0051 – The state folder on macOS, and backing up the state

- Status: accepted
- Implemented: yes
- Date: 2026-12-02

## Context

The state folder holds the import history, the sequence counters and the answers of the
guided import (ADR 0025, ADR 0029, ADR 0031). Losing it makes the next import copy every
file of a card again as a duplicate. Two things raise that risk (owner decision E5):

1. On macOS the state folder was `~/.local/state/framehive`, a hidden folder that neither
   Time Machine exclusions nor a user looking for "Framehive" would find, while the
   configuration lives in `~/Library/Application Support/framehive` (ADR 0032).
2. Nothing said what the folder holds or how to copy it.

There are no macOS users yet, so a move costs no migration.

## Decision

### 1. On macOS the state folder is the configuration folder

State and configuration share `~/Library/Application Support/framehive` on macOS, and
`XDG_STATE_HOME` is ignored there. The state files have their own names, so they do not
meet `config.yaml` or `profiles/`. On Linux nothing changes: `$XDG_STATE_HOME/framehive`
(ADR 0025 §1). This replaces the macOS half of ADR 0025 §1 and of ADR 0032's remark about
the state folder. Existing `~/.local/state/framehive` folders on macOS are not moved.

### 2. Two commands copy the state out and in

`framehive state export <folder>` and `framehive state import [--replace] <folder>` copy
the three state files to a plain folder and back (CLI-026). No archive format is used,
so no dependency is added; the folder can be put into any backup.

### 3. The user documentation names the state files and how to back them up

`docs/user/locations.md` lists the files, says that the state folder belongs into the
backup, and points to the two commands.

## Consequences

- A lost state folder is restored from an export instead of re-importing duplicates.
- Rebuilding the history from the sidecars is not part of this decision; it gets its own
  spec.
- A macOS machine that already ran an import before this change keeps its old state
  where it was; it is copied by hand or ignored.
