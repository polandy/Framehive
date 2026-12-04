// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Views of the `import` module of Framehive, bound to the ViewModels of the `import`
//! crate (architecture §4.1). Only an empty window exists so far.

#![deny(unsafe_code)]

/// The Rust bindings that Slint generates for the import views.
#[allow(
    missing_docs,
    unreachable_pub,
    unsafe_code,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::panic
)]
mod generated {
    slint::include_modules!();
}

pub use generated::ImportWindow;

#[cfg(test)]
mod tests {
    use slint::ComponentHandle;

    use super::ImportWindow;

    #[test]
    fn window_opens_and_closes_headless() {
        i_slint_backend_testing::init_no_event_loop();
        let window = ImportWindow::new().expect("the testing backend creates a window");
        window.set_heading("Import test".into());
        window.show().expect("the testing backend shows a window");
        assert!(window.window().is_visible());
        assert_eq!(window.get_heading(), "Import test");
        window.hide().expect("the testing backend hides a window");
        assert!(!window.window().is_visible());
    }
}
