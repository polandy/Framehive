<!--
SPDX-FileCopyrightText: 2026 Framehive contributors
SPDX-License-Identifier: GPL-3.0-or-later
-->

# ui-kit

Layer: `module-ui` (architecture §3, §4)

## Purpose

The Slint components and the theme that several `*-ui` crates share (ADR 0055). It holds
no module logic. The `*-ui` crates compile their views against `ui/ui-kit.slint` through
the library path `@ui-kit`, set in their `build.rs`.

## Public API

- `ui/ui-kit.slint`: the `Theme` global (colours, spacing) and the `Card` component.
  No Rust items: the crate has no code of its own.

## Dependencies

None. The consumers compile the files with `slint-build`.
