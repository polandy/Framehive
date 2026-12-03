<!--
SPDX-FileCopyrightText: 2026 Framehive contributors
SPDX-License-Identifier: GPL-3.0-or-later
-->

# import-wiring

Layer: `app` (architecture §3), a library without a binary (ADR 0052).

## Purpose

The wiring of the import that every app shares: `import_ports` builds the `ImportPorts`
from the real adapters, and `environment` holds the names of the environment variables,
the exit codes of the import and the one resolution of the home folder. `framehive-cli`
uses it; a GUI will.

## Public API

- `import_ports(file_system, state_folder, free_space)`: the `ImportPorts` of the
  import, with the state (sequence counters, import history) in `state_folder`.
- `environment`: the variable names (`HOME`, `XDG_*`, `NO_COLOR`, `FRAMEHIVE_*`), the
  exit codes `FILES_FAILED` and `NOT_STARTED`, and `home_folder`.
