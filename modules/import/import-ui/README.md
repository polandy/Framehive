<!--
SPDX-FileCopyrightText: 2026 Framehive contributors
SPDX-License-Identifier: GPL-3.0-or-later
-->

# import-ui

Layer: `module-ui` (architecture §3, §4)

## Purpose

Views of the import module, bound to the ViewModels of the `import` crate. It holds
only presentation and binding; all interaction logic stays in `import`
(architecture §4.1): the import screen (IMPORT-025), with the overview of the
Main mockup and the progress of the Progress mockup. The `.slint` files hold layout and
bindings only; groups, selection, job codes and the job requests come from the
`OverviewModel`, the progress from `JobProgress`, both in `import`.

Not built yet: reading a real source into the overview, enqueuing the jobs a start asks
for, a live progress feed, thumbnails, and the buttons the spec leaves out.

## Public API

- `ImportScreen`: an `ImportWindow` bound to an `OverviewModel`. `on_start` hands over the
  `JobRequest`s (one per group with selected files) once every job code is valid;
  `show_progress` switches to the progress view for a `JobProgress`.
- `ImportWindow`: the Slint window, generated from `ui/import-window.slint`
  (`import-main.slint`, `import-progress.slint`, `data.slint`). Tests run on Slint's
  testing backend (ADR 0055 §4) and carry `/// spec: IMPORT-025.n`.

## Dependencies

- `import`
- `ui-kit` (theme and components, compiled in through the `@ui-kit` library path)
- `slint` (ADR 0055); `slint-build` at build time, `i-slint-backend-testing` in tests
