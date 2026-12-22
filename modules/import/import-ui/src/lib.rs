// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Views of the `import` module of Framehive, bound to the ViewModels of the `import`
//! crate (architecture §4.1): the import screen (IMPORT-025). The `.slint` files only
//! display what the ViewModels hold; every action goes back to them.

#![deny(unsafe_code)]

mod binding;
mod screen;

pub use binding::ImportWindow;
pub use screen::ImportScreen;
