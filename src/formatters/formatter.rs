/*
 * formatter.rs
 *
 * Copyright (C) 2025 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
*/

/// Shared behavior for all formatters.
/// They take in text and return a formatted version of it.
pub trait Formatter: Send + Sync {
    /// Format `text` using `indents` spaces of indentation.
    /// On success returns the formatted text, on failure returns a translated
    /// user-facing error message.
    fn format(&self, text: &str, indents: u32) -> Result<String, String>;

    /// GTK sourceView language identifier for syntax highlighting.
    /// Set to `None` to disable syntax highlighting.
    fn syntax_language(&self) -> Option<&'static str>;

    /// GTK sourceView line numbers visibility. Set to `true` to show line numbers,
    /// `false` to hide them.
    fn show_line_numbers(&self) -> bool;

    /// Open dialog file extension filters. Return `None` to disable file extension
    /// filters and show all files. Extensions are specified as a comma-separated
    /// list of extensions, e.g. "json,js,ts".
    fn open_dialog_filter_extensions(&self) -> Option<&'static str>;

    /// Label for the action button (shown in the text area toolbar).
    fn action_button_label(&self) -> String;

    /// Text area title
    fn text_area_title(&self) -> String;

    /// Whether the tool options are shown or hidden.
    fn show_tool_options(&self) -> bool;
}
