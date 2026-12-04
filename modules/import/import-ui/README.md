<!--
SPDX-FileCopyrightText: 2026 Framehive contributors
SPDX-License-Identifier: GPL-3.0-or-later
-->

# import-ui

Layer: `module-ui` (architecture §3, §4)

## Purpose

Views of the import module, bound to the ViewModels of the `import` crate. It holds
only presentation and binding; all interaction logic stays in `import`
(architecture §4.1). So far it holds an empty window; the import screen follows
(IMPORT-025).

## Public API

- `ImportWindow`: the Slint window of the import screen, generated from
  `ui/import-window.slint`. Its test runs on Slint's testing backend (ADR 0055 §4).

## Dependencies

- `import`
- `ui-kit` (theme and components, compiled in through the `@ui-kit` library path)
- `slint` (ADR 0055); `slint-build` at build time, `i-slint-backend-testing` in tests
