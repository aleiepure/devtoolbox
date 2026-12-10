/*
 * formatter.rs
 *
 * Copyright (C) 2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

use crate::core::options::{ToolOption, ToolOptions};

/// Shared behavior for all formatters.
/// They take in text and return a formatted version of it.
pub trait Formatter: Send + Sync {
    /// Format `text` using the options provided.
    /// On success returns the formatted text, on failure returns a translated
    /// user-facing error message.
    fn format(&self, text: &str, options: &ToolOptions) -> Result<String, String>;

    /// Options shown in the UI, in display order. Return an empty list to hide
    /// the group.
    fn options(&self) -> Vec<ToolOption> {
        Vec::new()
    }

    /// GTK sourceView language identifier for syntax highlighting.
    /// Set to `None` to disable syntax highlighting.
    fn syntax_language(&self) -> Option<&'static str>;

    /// Option-aware variant of [`Formatter::syntax_language`]. `FormatterView`
    /// calls this whenever an option changes, so a formatter can change the syntax
    /// highlighting based on the current options.
    fn syntax_language_for(&self, _options: &ToolOptions) -> Option<&'static str> {
        self.syntax_language()
    }

    /// GTK sourceView line numbers visibility. Set to `true` to show line numbers,
    /// `false` to hide them.
    fn show_line_numbers(&self) -> bool;

    /// Open dialog file extension filters. Return `None` to disable file extension
    /// filters and show all files. Extensions are specified as a comma-separated
    /// list of extensions, e.g. "json,js,ts".
    fn open_dialog_filter_extensions(&self) -> Option<&'static str>;

    /// Label for the action button (shown in the text area toolbar).
    fn action_button_label(&self) -> String;

    /// Option-aware variant of [`Formatter::action_button_label`].
    /// `FormatterView` calls this whenever an option changes, so a formatter
    /// can relabel its button based on the current options.
    fn action_button_label_for(&self, _options: &ToolOptions) -> String {
        self.action_button_label()
    }

    /// Text area title
    fn text_area_title(&self) -> String;

    /// Option-aware variant of [`Formatter::text_area_title`].
    /// `FormatterView` calls this whenever an option changes, so a formatter
    /// can relabel its text area based on the current options.
    fn text_area_title_for(&self, _options: &ToolOptions) -> String {
        self.text_area_title()
    }
}
