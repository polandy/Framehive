# Open work

One line per item, newest at the end. A finished item is deleted. Open questions about a
feature live in its spec, decisions in `docs/dev/adr/`. Add items with `/todo`.

## Open

- [ ] Extend the module template in `xtask/templates/module/` once the kernel has the `Module` contract, `kernel::testing::module_conformance` and `ui-kit`: implement `Module`, call the conformance suite, add a Slint view (architecture §4.5) — gated: waits for the GUI milestone, skip it until then (owner decision #68, 2026-11-08) (2026-10-19)
- [ ] Store reference pixel hashes for aarch64-darwin in the LibRaw version test — on macOS it compares only sizes until the hashes are measured on a Mac (PREVIEWS-001, ADR 0028) (2026-11-03)
- [ ] Keep RAW and Remove RAWs in the GUI: key `R`, the filter, the index and the summary with the two thumbnail groups (LIBRARY-002.1, .2, .8, .13, .14; LIBRARY-001.15, .16), on the Remove RAWs model of the `library` module; the CLI commands are done (CLI-018, #109). Gated: waits for the GUI milestone (2026-11-09)
- [ ] Name OS reasons in plain words everywhere (CLI-019): the `left out … cannot be read: File name too long (os error 36)` line and `cannot tell the free space at …: … (os error N)` still show the raw error; the `import` module formats the text, so it needs a plain-reason type its callers share (2026-12-02)
- [ ] Binary tests for the two criteria left in `- E2e-owed:`: CLI-013.6 needs two cameras, but libgphoto2's `vusb` driver serves one; CLI-021.2 needs debug and trace events, which no import code path emits yet (2026-12-02)
