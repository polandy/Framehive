// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Reading the person's answers in the dialog of the guided import (CLI-027).

use devices::Device;

use super::{Dialog, NOT_TEXT, Stop};
use crate::guided::events::Event;

impl Dialog<'_> {
    /// Shows `prompt` and waits for a line, polling the devices meanwhile. Returns the
    /// line without surrounding whitespace.
    ///
    /// # Errors
    ///
    /// [`Stop::Quit`] for `q` or the end of input, [`Stop::CardPulled`] when `card` is
    /// pulled meanwhile.
    pub(in crate::guided) fn prompt(
        &mut self,
        prompt: &str,
        card: Option<&Device>,
    ) -> Result<String, Stop> {
        self.flush_held();
        self.write(prompt);
        loop {
            match self.events.next_event() {
                Event::Line(line) => {
                    let answer = line.trim();
                    if answer == "q" {
                        return Err(Stop::Quit);
                    }
                    return Ok(answer.to_owned());
                }
                Event::End => return Err(self.end_of_input()),
                Event::Failed(reason) => return Err(self.input_failed(reason)),
                Event::Invalid => {
                    self.write("\n");
                    self.say(NOT_TEXT);
                    self.write(prompt);
                }
                Event::Tick => {
                    let changes = self.poll_quietly();
                    if changes.is_empty() {
                        continue;
                    }
                    let lines = self.apply_changes(&changes);
                    self.held.extend(lines);
                    if card.is_some_and(|card| changes.removed.contains(card)) {
                        self.write("\n");
                        self.flush_held();
                        return Err(Stop::CardPulled);
                    }
                }
            }
        }
    }

    /// Ends the open prompt line, so that the shell starts on a line of its own.
    pub(super) fn end_of_input(&mut self) -> Stop {
        self.write("\n");
        Stop::Quit
    }

    /// Ends the dialog because the input cannot be read; the exit code reports it.
    pub(super) fn input_failed(&mut self, reason: String) -> Stop {
        self.input_error = Some(reason);
        self.end_of_input()
    }
}
