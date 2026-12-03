# CLI-028 – Import and library guards

- Status: implemented
- Module: cli (`apps/cli`)
- Origin: N5
- Depends on: CLI-001, CLI-018

## Purpose

Three commands stop early or say what they did not do, instead of failing file by file
or staying silent.

## Behaviour

**Writable destinations.** Before the first copy, a run that is not a dry run creates and
removes a small file in every import, video and backup destination (CLI-001, CLI-005,
CLI-012). A folder that cannot be written to stops the run with exit code 2 and
`error: the destination <path> cannot be written to: <reason>`.

**Subfolders.** `framehive library remove-raws` on a folder with no assets of its own
prints `No assets in this folder itself; <n> subfolder(s) was/were not looked at.` when it
has subfolders.

**Keep RAW without a RAW.** `framehive library keep-raw` on an asset without a RAW
marks it and warns on standard error:
`warning: <folder>/<base> has no RAW; the mark has no effect yet`.

## Acceptance criteria

### CLI-028.1 – A destination that cannot be written to
- **Given** an existing read-only import destination and a source with a file
- **When** the import runs
- **Then** standard error starts with `error: the destination <path> cannot be written to: `,
  nothing is copied, and the exit code is 2

### CLI-028.2 – A folder with only subfolders
- **Given** a folder that holds only two subfolders
- **When** `framehive library remove-raws <folder>` runs
- **Then** the output has the line `No assets in this folder itself; 2 subfolders were not looked at.`

### CLI-028.3 – Keep RAW on a JPEG without a RAW
- **Given** `A.JPG` without a RAW
- **When** `framehive library keep-raw A.JPG` runs
- **Then** standard output has `Keep RAW on: <folder>/A` and standard error has
  `warning: <folder>/A has no RAW; the mark has no effect yet`

## Out of scope

- Probing in a dry run: it writes nothing.

## Open questions

–

## History

| Date | Change |
|---|---|
| 2026-12-03 | Created from the review of the CLI |
