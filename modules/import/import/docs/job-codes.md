<!--
SPDX-FileCopyrightText: 2026 Framehive contributors
SPDX-License-Identifier: GPL-3.0-or-later
-->

# Job codes

A job code (IMPORT-006) is validated by `JobCode::parse`: trimmed, 1–64 characters,
no `/`, no control character and not dots only. The plan passes it to the `{job}` token, and
`require_job_code` and `require_video_job_code` refuse an import whose name template or
video name template uses `{job}` without one.
`RecentJobCodes` keeps the job codes used before, the most recently used first, each
once and at most ten; the caller stores and restores it.
