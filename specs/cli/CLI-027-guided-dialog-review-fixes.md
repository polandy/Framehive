# CLI-027 – Guided dialog: counts, nothing new and input errors

- Status: implemented
- Module: cli (`apps/cli`)
- Origin: N4
- Depends on: CLI-003, CLI-008

## Purpose

The guided import summary says what is new, asks nothing when there is nothing to
import, and survives a line of input that is not text.

## Behaviour

**Counts.** The summary line is `<card>: <n> files`, then ` (<x> new, <y> imported before)`
when a file is imported before (CLI-008), then `, <z> left out` when a file is left out,
then the size and the capture dates (CLI-003.1).

**Nothing new.** When every file is imported before, the dialog prints `Nothing new.` and
shows no summary. With backup destinations (CLI-006) it asks
`Nothing new. Check backups anyway? [y/N]: ` first, and `y` goes on to the summary.

**Input.** A line that is not valid UTF-8 prints
`That line is not valid text; please type it again.` and asks again. Ctrl+D ends the
dialog with code 0. A read error prints `error: cannot read standard input: <reason>` to
standard error and exits with code 2.

## Acceptance criteria

### CLI-027.1 – The summary counts new files
- **Given** a card with four files, three of them imported before
- **When** the plan summary is shown
- **Then** it reads `EOS_DIGITAL: 4 files (1 new, 3 imported before), 40.0 MB`

### CLI-027.2 – Nothing new
- **Given** a card whose files are all imported before, and no backup destination
- **When** the plan summary would be shown
- **Then** the dialog prints `Nothing new.` and does not offer to import

### CLI-027.3 – A line that is not text
- **Given** any prompt of the dialog
- **When** the input line is not valid UTF-8
- **Then** the dialog prints `That line is not valid text; please type it again.` and
  asks again

## Out of scope

- The template preview: CLI-008.13.

## Open questions

–

## History

| Date | Change |
|---|---|
| 2026-12-03 | Created from the review of the guided import |
