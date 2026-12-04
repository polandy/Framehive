# 0053 – A nightly mutation-testing report with cargo-mutants

- Status: accepted
- Implemented: yes
- Date: 2026-12-03

## Context

Line coverage says which code the tests run, not whether they would notice a wrong
result. Mutation testing changes the code (`>` to `>=`, a body to `Default::default()`)
and checks that a test fails. A mutant that survives points at a test that asserts too
little. The project-potential report of 2026-12-02 (measure 12) asked for it, with the
owner's decision to report first and to decide on a gate after two to four weeks.

A full run rebuilds and tests the workspace once per mutant, so it takes hours and its
duration depends on the machine. It does not fit `cargo xtask ci` (CLAUDE.md rule 4
asks for deterministic, fast checks).

## Decision

1. **cargo-mutants**, from the Nix shell, as a development tool; it is not a dependency
   of any crate, so `dependencies.yaml` is untouched (ADR 0009).
2. **A nightly workflow** (`.github/workflows/mutants.yml`) runs `cargo mutants
   --workspace --test-tool nextest` and never fails on surviving mutants. `xtask` is
   excluded: it is tooling, not product code.
3. **`cargo xtask mutants-report`** reads `mutants.out/outcomes.json` and prints a
   Markdown table per module (caught, missed, timeout, unviable, score) and the first
   surviving mutants of each module. The workflow writes it to the job summary and
   uploads `mutants.out` as an artifact.
4. **Not a gate.** After two to four weeks of reports the owner decides whether a
   threshold per module becomes a required check, in a new ADR.

## Alternatives

- **Mutation testing in `cargo xtask ci`:** hours per run; rejected.
- **Only on the files a PR changes (`--in-diff`):** a later gate option, not a report.

## Consequences

- Surviving mutants become visible per module, without blocking any PR.
- Nightly CI minutes grow by up to the 340-minute job limit; a run that hits it
  uploads what it has, and the report then covers the finished mutants only.
