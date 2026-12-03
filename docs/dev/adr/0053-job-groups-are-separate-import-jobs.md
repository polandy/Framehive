# 0053 – Job groups are separate import jobs

- Status: accepted
- Implemented: no
- Date: 2026-12-03

## Context

A card often holds several shoots, and the photographer wants a job code and a target
for each (R9). An import takes one job code (IMPORT-006) and one run, so today the shoots
of one card get one code, or the photographer imports the card several times. Job
detection (IMPORT-024) finds the shoots from the pauses between shots. The import model
must decide what a detected group is.

## Decision

### 1. A job group is a separate import job

A job group is the output of a pure detector over the grouped assets of one source
(IMPORT-024). Each group is imported by an import job of its own (IMPORT-015) with its own
job code. It is not a new layer: there is no group type in the kernel, the catalog or the
import history, and the import module's run, plan and report stay as they are. Groups
exist in the detector's output and in the frontends, which enqueue one import job per
group.

### 2. Numbering and conflicts continue across groups

The frontend plans and enqueues the groups in capture order, one after the other, as it
does for several sources (CLI-015). Sequence ranges and target names are reserved at
enqueue (ADR 0036), so a group continues the numbers and the names of the group before
it, with no change to the reservation. A dry run uses the dry-run memory (IMPORT-016).

### 3. Detection is opt-in per command and set in the profile

The gap is the profile key `job_gap_minutes` (default 240, `0` is off) and the flag
`--job-gap`. Detection only shows the groups; `framehive import` imports one job unless
`--split-jobs` is given, so no existing command changes its result. The guided import asks
for a job code per group.

### 4. The groups of one source run one after another

All jobs of one source name its source device as a resource (ADR 0036), so they run in
order. Parallelism between sources stays as it is.

## Consequences

- No change to the kernel, the ports, the import history or the file formats; the profile
  gains `schema_version` 4 with one key.
- A group is not stored: a later import of the same card detects its groups again, and
  files already imported are skipped by their history (IMPORT-004), per group as before.
- A RAW file and its JPEG are one asset and never split, because detection runs after
  grouping.
- A shoot that crosses a pause longer than the gap is split in two groups; the
  photographer gives both the same code, or raises the gap.

## Alternatives

- **A group layer between import and job:** a new type everywhere for a result the
  existing job and its reservation already give. Rejected.
- **One job with several job codes:** the `{job}` token, the history and the report all
  assume one code per run, and a partly failed shoot could not be told apart. Rejected.
