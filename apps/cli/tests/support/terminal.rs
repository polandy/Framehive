// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Runs the binary on a pseudo-terminal, as the guided import needs (CLI-002.1,
//! ADR 0050).

use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::OwnedFd;
use std::process::{Command, ExitStatus, Stdio};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};
use rustix::termios::{LocalModes, OptionalActions, OutputModes, tcgetattr, tcsetattr};

/// How long a wait for the binary's output may take before the test fails.
const WAIT_DEADLINE: Duration = Duration::from_secs(30);

/// What a run on the terminal printed, and how it ended.
pub(crate) struct Transcript {
    /// What the terminal showed, with the line breaks the binary wrote.
    pub(crate) output: String,
    /// Standard error, a pipe of its own.
    pub(crate) errors: String,
    pub(crate) status: ExitStatus,
}

/// Runs `command` with a terminal as standard input and output, types each line of
/// `script` and then Ctrl+D, and waits until it exits.
pub(crate) fn run_on_terminal(command: Command, script: &[&str]) -> Transcript {
    run_on_terminal_with(command, |terminal| {
        for line in script {
            terminal.type_line(line);
        }
    })
}

/// What the binary has written so far, shared with the thread that reads it.
type Shown = Arc<(Mutex<String>, Condvar)>;

/// The keyboard of a run on the terminal, which can also wait for what the binary shows.
pub(crate) struct Terminal {
    input: File,
    shown: Shown,
    waited_until: usize,
}

impl Terminal {
    pub(crate) fn type_line(&mut self, line: &str) {
        self.input
            .write_all(format!("{line}\n").as_bytes())
            .unwrap();
    }

    /// Types `bytes` as they are, for a line that is not valid UTF-8.
    pub(crate) fn type_bytes(&mut self, bytes: &[u8]) {
        self.input.write_all(bytes).unwrap();
    }

    /// Blocks until the output has `text` after what an earlier wait has seen; fails
    /// with the screen so far after [`WAIT_DEADLINE`].
    pub(crate) fn wait_for(&mut self, text: &str) {
        let (output, changed) = &*self.shown;
        let from = self.waited_until;
        let (output, timeout) = changed
            .wait_timeout_while(output.lock().unwrap(), WAIT_DEADLINE, |output| {
                !output[from..].contains(text)
            })
            .unwrap();
        assert!(
            !timeout.timed_out(),
            "no {text:?} within {WAIT_DEADLINE:?}; the screen so far:\n{}",
            *output
        );
        self.waited_until = from + output[from..].find(text).unwrap() + text.len();
    }
}

/// Like [`run_on_terminal`], with `act` typing on the [`Terminal`]; then Ctrl+D.
pub(crate) fn run_on_terminal_with(
    mut command: Command,
    act: impl FnOnce(&mut Terminal),
) -> Transcript {
    let master = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY).unwrap();
    grantpt(&master).unwrap();
    unlockpt(&master).unwrap();
    let terminal_name = ptsname(&master, Vec::new()).unwrap();
    let terminal = File::options()
        .read(true)
        .write(true)
        .open(terminal_name.to_str().unwrap())
        .unwrap();
    plain_mode(&terminal);
    command
        .stdin(terminal.try_clone().unwrap())
        .stdout(terminal)
        .stderr(Stdio::piped());
    let child = command.spawn().unwrap();
    // The command holds the terminal's files; the output ends only when all are closed.
    drop(command);
    let shown = Shown::default();
    let reader = read_until_closed(master.try_clone().unwrap(), Arc::clone(&shown));
    let mut terminal = Terminal {
        input: File::from(master),
        shown,
        waited_until: 0,
    };
    act(&mut terminal);
    // The binary may have quit already, which closes the terminal.
    let _ = terminal.input.write_all(b"\x04");
    let finished = child.wait_with_output().unwrap();
    Transcript {
        output: reader.join().unwrap(),
        errors: String::from_utf8(finished.stderr).unwrap(),
        status: finished.status,
    }
}

/// Turns off the echo of typed lines and the `\r` before each line break, so the
/// output is only what the binary wrote.
fn plain_mode(terminal: &File) {
    let mut modes = tcgetattr(terminal).unwrap();
    modes.local_modes.remove(LocalModes::ECHO);
    modes.output_modes.remove(OutputModes::OPOST);
    tcsetattr(terminal, OptionalActions::Now, &modes).unwrap();
}

/// Reads the terminal's output on a thread until the binary closes it; Linux then
/// fails the read with `EIO`.
fn read_until_closed(master: OwnedFd, shown: Shown) -> thread::JoinHandle<String> {
    thread::spawn(move || {
        let mut output = Vec::new();
        let mut buffer = [0; 4096];
        let mut file = File::from(master);
        while let Ok(count) = file.read(&mut buffer) {
            if count == 0 {
                break;
            }
            output.extend_from_slice(&buffer[..count]);
            let (text, changed) = &*shown;
            *text.lock().unwrap() = String::from_utf8_lossy(&output).into_owned();
            changed.notify_all();
        }
        String::from_utf8(output).unwrap()
    })
}
