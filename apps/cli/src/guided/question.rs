// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The yes-or-no questions of the guided import.

use devices::Device;

use super::dialog::{Dialog, Stop};

impl Dialog<'_> {
    /// Asks `y` or `n`, with yes as default.
    pub(super) fn ask_yes(&mut self, prompt: &str, card: Option<&Device>) -> Result<bool, Stop> {
        self.ask_yes_or_no(prompt, card, true)
    }

    /// Asks `y` or `n`; Enter answers `default_yes`.
    pub(super) fn ask_yes_or_no(
        &mut self,
        prompt: &str,
        card: Option<&Device>,
        default_yes: bool,
    ) -> Result<bool, Stop> {
        loop {
            match self.prompt(prompt, card)?.as_str() {
                "" => return Ok(default_yes),
                "y" | "Y" => return Ok(true),
                "n" | "N" => return Ok(false),
                _ => self.say("Please answer y or n."),
            }
        }
    }
}
