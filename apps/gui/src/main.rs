// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The `framehive-gui` binary: opens the main window and runs the event loop (ADR 0055 §2).

#![deny(unsafe_code)]

use import_ui::ImportWindow;
use slint::ComponentHandle;

fn main() -> Result<(), slint::PlatformError> {
    main_window()?.run()
}

/// The window the GUI opens at start.
fn main_window() -> Result<ImportWindow, slint::PlatformError> {
    ImportWindow::new()
}

#[cfg(test)]
mod tests {
    use slint::ComponentHandle;

    use super::main_window;

    #[test]
    fn main_window_shows_headless() {
        i_slint_backend_testing::init_no_event_loop();
        let window = main_window().expect("the testing backend creates a window");
        window.show().expect("the testing backend shows a window");
        assert!(window.window().is_visible());
    }
}
