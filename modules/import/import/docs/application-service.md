<!--
SPDX-FileCopyrightText: 2026 Framehive contributors
SPDX-License-Identifier: GPL-3.0-or-later
-->

# The application service

The `view_model` module holds the state of the guided import that does not depend on how
it is shown (ADR 0055). Each type is a plain struct without I/O; the ports for time,
files, devices and the database stay injected into `ImportRun` and `ImportJob`. The
terminal in `apps/cli` and the window of the GUI only show this state and call its
actions.

| Type | Role |
|---|---|
| `TemplateChoice`, `TEMPLATE_PRESETS`, `preset_text` | The template step: presets, the remembered default and an own template (CLI-002) |
| `JobCodeChoice` | The job code step: recent codes, a number or a new code (CLI-002) |
| `BackupAnswer` | What an answer at the backup destination prompt asks for (CLI-006) |
| `PlanSummary` | The counts and capture dates of a planned run (CLI-003) |
