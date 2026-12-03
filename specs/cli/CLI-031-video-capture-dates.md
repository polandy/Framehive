# CLI-031 – Capture dates of videos in the commands

- Status: implemented
- Module: cli (`apps/cli`)
- Origin: F2, N23
- Depends on: CLI-001, CLI-002, CORE-005

## Purpose

A MOV, MP4 or M4V video is dated by its creation time (CORE-005.15), and a file dated
by its modification time is marked in the guided import preview as in the import
report (CLI-001.7).

## Acceptance criteria

### CLI-031.1 – The preview marks a file dated by modification time
- **Given** a card with a file without a capture time
- **When** a template is previewed in the guided import
- **Then** its line ends with `(dated by modification time: <reason>)`

### CLI-031.2 – A video is filed by its creation time
- **Given** a source with `clip.MOV` whose `mvhd` creation time is 2026-09-03 and whose
  modification time is 2026-10-17
- **When** `framehive import` runs with the default template
- **Then** the line is `copied  clip.MOV -> 2026/2026-09-03/clip.MOV` without a note

## Out of scope

- Reading the creation time: CORE-005. Pairs of RAW and JPEG files: issue 233.

## History

| Date | Change |
|---|---|
| 2026-12-03 | Initial version and implemented |
