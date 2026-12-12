/*
 * save_toast.rs
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

use gettextrs::gettext;
use gtk::{gio, glib};

/// Shows a toast notification after a file has been saved. A button allows to
/// open the file in the default application.
pub fn show_saved_toast(
    overlay: &adw::ToastOverlay,
    parent_window: Option<gtk::Window>,
    saved_path: &str,
) {
    let file = gio::File::for_path(saved_path);

    let toast = adw::Toast::builder()
        .title(gettext("Saved Successfully"))
        .button_label(gettext("Open File"))
        .build();
    toast.connect_button_clicked(move |_| {
        let file = file.clone();
        let window = parent_window.clone();
        glib::spawn_future_local(async move {
            let launcher = gtk::FileLauncher::new(Some(&file));
            if let Err(err) = launcher.launch_future(window.as_ref()).await {
                eprintln!("Failed to open file: {err}");
            }
        });
    });
    overlay.add_toast(toast);
}
