# Open work

One line per item, newest at the end. A finished item is deleted. Open questions about a
feature live in its spec, decisions in `docs/dev/adr/`. Add items with `/todo`.

## Open

- [ ] Finish the import screen (IMPORT-025): read a real source or camera into `OverviewModel` (capture times, import history), enqueue the started `JobRequest`s on the job queue from `apps/gui`, feed `JobProgress` from the job events, add thumbnails, and attach the review screenshots of ADR 0019 (2026-12-04)
- [ ] Extend the module template in `xtask/templates/module/` once the kernel has the `Module` contract, `kernel::testing::module_conformance` and `ui-kit`: implement `Module`, call the conformance suite, add a Slint view (architecture §4.5) — the GUI milestone has started (ADR 0055, IMPORT-025) (2026-10-19)
- [ ] Store reference pixel hashes for aarch64-darwin in the LibRaw version test — on macOS it compares only sizes until the hashes are measured on a Mac (PREVIEWS-001, ADR 0028) (2026-11-03)
- [ ] Keep RAW and Remove RAWs in the GUI: key `R`, the filter, the index and the summary with the two thumbnail groups (LIBRARY-002.1, .2, .8, .13, .14; LIBRARY-001.15, .16), on the Remove RAWs model of the `library` module; the CLI commands are done (CLI-018, #109). The GUI milestone has started (ADR 0055); build it after the import screen (2026-11-09)
- [ ] Binary tests for the criteria left in `- E2e-owed:` (6 of 20, owner decision E7; CLI-029.3, .5, .6, .7 need a terminal or device timing and stay unit-tested): CLI-013.6 needs two cameras, but libgphoto2's `vusb` driver serves one; CLI-021.2 needs debug and trace events, which no import code path emits yet (2026-12-02)
