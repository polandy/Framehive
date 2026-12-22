<!--
SPDX-FileCopyrightText: 2026 Framehive contributors
SPDX-License-Identifier: GPL-3.0-or-later
-->

# framehive-gui

Layer: `app` (architecture §3)

## Purpose

The GUI binary (ADR 0055 §2). It opens the window of `import-ui` and owns the event
loop. It holds no logic that a ViewModel can hold. It will wire the concrete adapters
through `import-wiring` (ADR 0052) once the import screen has ViewModels to wire.

## Usage

```
nix develop -c cargo run -p framehive-gui
```
