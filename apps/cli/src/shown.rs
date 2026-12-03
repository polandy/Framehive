// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Names from a card or a history are untrusted text: before a line prints one, its
//! control characters are escaped, so a name cannot forge a line or drive the terminal.

use std::fmt::Write;
use std::path::Path;

/// A path as a line prints it: lossy (each invalid byte becomes U+FFFD) and on one line.
pub(crate) fn path(path: &Path) -> String {
    on_one_line(&path.to_string_lossy())
}

/// A path as a line prints it, with the home folder written as `~` (CLI-029).
pub(crate) fn path_in_home(path: &Path, home: Option<&Path>) -> String {
    match home.and_then(|home| path.strip_prefix(home).ok()) {
        Some(rest) if rest.as_os_str().is_empty() => "~".to_owned(),
        Some(rest) => on_one_line(&format!("~/{}", rest.to_string_lossy())),
        None => self::path(path),
    }
}

/// `value` with each control character (C0, DEL and C1) escaped as in the JSON format
/// (CLI-009), so a name with a line break or an escape sequence stays inert.
pub(crate) fn on_one_line(value: &str) -> String {
    let mut line = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '\n' => line.push_str("\\n"),
            '\r' => line.push_str("\\r"),
            '\t' => line.push_str("\\t"),
            // Writing to a String does not fail.
            control if control.is_control() => {
                let _ = write!(line, "\\u{:04x}", u32::from(control));
            }
            other => line.push(other),
        }
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn control_characters_are_escaped_and_everything_else_is_kept() {
        assert_eq!(
            on_one_line("a\nb\rc\td\u{1}e\u{7f}f\u{85}g\\h\u{fffd}ü"),
            "a\\nb\\rc\\td\\u0001e\\u007ff\\u0085g\\h\u{fffd}ü"
        );
    }

    /// spec: CLI-029.1
    #[test]
    fn the_home_folder_is_written_as_a_tilde() {
        let home = Some(Path::new("/home/ada"));

        assert_eq!(path_in_home(Path::new("/home/ada"), home), "~");
        assert_eq!(
            path_in_home(Path::new("/home/ada/Pictures"), home),
            "~/Pictures"
        );
        assert_eq!(
            path_in_home(Path::new("/home/adam/x"), home),
            "/home/adam/x"
        );
        assert_eq!(path_in_home(Path::new("/home/ada/x"), None), "/home/ada/x");
    }

    #[test]
    fn an_escape_sequence_in_a_path_is_inert() {
        assert_eq!(
            path(Path::new("/card/\u{1b}[2Jx.jpg")),
            "/card/\\u001b[2Jx.jpg"
        );
    }
}
