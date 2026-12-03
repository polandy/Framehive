# IMPORT-023 – Length of target names

- Status: implemented
- Module: import
- Origin: N26
- Depends on: IMPORT-001, IMPORT-004

## Purpose

A file system refuses a name of more than 255 bytes. A template that renders such a name
must fail when the import is planned, so the preview shows it, instead of failing in the
middle of the copy.

## Behaviour

Each folder name of a rendered target may have at most 255 bytes. The file name may have
at most 245 bytes, which keeps the room for a conflict suffix such as `-9999` and for
`.part` (IMPORT-004). A longer name makes the file fail with the rendered segment, its
length and the limit, in the plan, the preview and the dry run.

## Acceptance criteria

### IMPORT-023.1 – A file name keeps room for a suffix and `.part`
- **Given** the template `{job}.{ext}` and a job code that renders the file name to 245
  bytes, and in another run to 246 bytes
- **When** the name is rendered
- **Then** 245 bytes are accepted, and 246 bytes fail with a message naming the segment,
  its 246 bytes and the limit of 245

### IMPORT-023.2 – A folder may use all 255 bytes
- **Given** the template `{job}/{name}.{ext}` and a job code of 255 bytes, and in
  another run of 256 bytes
- **When** the name is rendered
- **Then** 255 bytes are accepted, and 256 bytes fail with the limit of 255

## Out of scope

- The length of the whole path: the file system's own limit applies.

## History

| Date | Change |
|---|---|
| 2026-12-03 | Initial version and implemented, from the code review of 2026-12-02 |
