// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The progress line of `framehive import` on a terminal: the one line of the guided
//! import, over all sources, redrawn after each file (CLI-029).

use std::io::Write;
use std::time::Duration;

use crate::guided::{Progress, progress_line_fitting};

/// The counts behind the line and the width of what is drawn.
pub(super) struct LiveProgress {
    progress: Progress,
    columns: usize,
    drawn: usize,
}

impl LiveProgress {
    /// A line for a terminal of `columns` columns, with nothing planned yet.
    pub(super) fn new(columns: usize) -> Self {
        LiveProgress {
            progress: Progress::default(),
            columns,
            drawn: 0,
        }
    }

    /// Adds the files of one planned source to the total.
    pub(super) fn plan(&mut self, files: usize, bytes: u64) {
        self.progress.total_files += files;
        self.progress.total_bytes += bytes;
    }

    /// Counts one finished file of `size` bytes, `elapsed` after the start.
    pub(super) fn finish_file(&mut self, size: u64, elapsed: Duration) {
        self.progress.done_files += 1;
        self.progress.done_bytes += size;
        self.progress.elapsed = elapsed;
    }

    /// Writes `lines` over the line, then draws the line again while files are left.
    pub(super) fn print(&mut self, output: &mut dyn Write, lines: &[u8]) {
        let _ = write!(output, "\r{}\r", " ".repeat(self.drawn));
        self.drawn = 0;
        let _ = output.write_all(lines);
        self.draw(output);
    }

    /// Redraws the line, or blanks it once every planned file is done.
    pub(super) fn draw(&mut self, output: &mut dyn Write) {
        if self.progress.done_files >= self.progress.total_files {
            let _ = write!(output, "\r{}\r", " ".repeat(self.drawn));
            self.drawn = 0;
        } else {
            let line = progress_line_fitting(&self.progress, self.columns);
            let width = line.chars().count();
            let blank = " ".repeat(self.drawn.saturating_sub(width));
            let _ = write!(output, "\r{line}{blank}");
            self.drawn = width;
        }
        let _ = output.flush();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// spec: CLI-029.6
    #[test]
    fn the_line_is_redrawn_after_a_file_and_blanked_when_all_are_done() {
        let mut live = LiveProgress::new(79);
        let mut output = Vec::new();
        live.plan(2, 20_000_000);

        live.finish_file(10_000_000, Duration::ZERO);
        live.draw(&mut output);
        live.finish_file(10_000_000, Duration::ZERO);
        live.draw(&mut output);

        let text = String::from_utf8(output).unwrap();
        assert!(text.starts_with("\r  1/2 files  10.0/20.0 MB  -- MB/s  --:-- left"));
        assert!(text.ends_with('\r'));
    }
}
