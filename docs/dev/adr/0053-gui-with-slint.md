# 0053 – The GUI with Slint

- Status: accepted
- Implemented: no
- Date: 2026-12-03

## Context

ADR 0002 chose Slint for the UI and kept application logic in ViewModels. The import
is complete in the CLI, so the GUI milestone starts with the import screen. This ADR
fixes the dependency, the binary, the place of the import's application service and the
way GUI tests run, so the first GUI change needs no further architecture decision.

## Decision

### 1. Slint is a dependency with native code

`slint` (and its build crate `slint-build`) is a direct dependency with an entry in
`dependencies.yaml` (ADR 0009). It builds native code: a renderer and a windowing
backend that talk to the platform. Only these crates may depend on it:

- every `*-ui` crate (layer `module-ui`),
- `ui-kit` (shared components and the theme, layer `module-ui`),
- `apps/gui`.

No domain, kernel, service, module or adapter crate depends on it, and the entry's
`allowed_crates` names exactly these. The entry names the renderer and the backend by
feature, so the native libraries are visible in `cargo xtask check-dependencies` and
`cargo deny`. The Nix shell and package provide them (ADR 0007).

### 2. `apps/gui` is the GUI binary

`apps/gui` (package `framehive-gui`, layer `app`) is the second app next to
`apps/cli`. It wires the concrete adapters through `import-wiring` (ADR 0052), opens
the window and owns the event loop. It holds no logic that a ViewModel can hold.

### 3. The import's application service is `modules/import/import`

The use cases of the import screen (scan, plan, free space, enqueue, progress, stop)
live in the `import` module as ViewModels in plain Rust, without Slint, on top of the
import job (IMPORT-015). They are ports-only, so the CLI and the GUI can share them.
No new crate is added. `modules/import/import-ui` holds the Slint views that bind to
these ViewModels. The orchestration that still lives in `apps/cli` moves into the
module when the GUI needs it, in the same change.

### 4. GUI tests run on the Slint testing backend

Tests of `*-ui`, `ui-kit` and `apps/gui` use Slint's testing backend
(`i-slint-backend-testing`, a dev-dependency of these crates only). It has no window,
no display and no GPU, so tests run headless in CI on Linux and macOS. They
are deterministic as ADR 0006 asks:

- Time comes from the `Clock` port; a test drives timers and animations by advancing the
  backend's mock time, never by waiting.
- A test sets properties and invokes callbacks of the component, then reads properties
  back. It does not compare pixels.
- ViewModels are tested without Slint at the lowest layer that can express the
  behaviour (CLAUDE.md, workflow 3); a GUI test covers only the binding.
- Review screenshots are separate from tests (ADR 0019).

## Alternatives considered

- **A new `import-app` crate for the service.** Outside the module template and no
  need: the module already holds use cases and ViewModels (architecture §4). Rejected.
- **Put the service in `apps/gui`.** The CLI could not share it. Rejected.
- **Pixel-snapshot tests.** Depend on fonts, renderer and platform. Rejected (ADR 0006).

## Consequences

- The first GUI change adds the `dependencies.yaml` entry, `ui-kit`, `import-ui` and
  `apps/gui` in one step, with the specs for the screen.
- A later toolkit switch still only affects `*-ui`, `ui-kit` and `apps/gui` (ADR 0002).
- The build needs the native libraries of Slint in the Nix shell on both platforms.
