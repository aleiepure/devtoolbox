/*
 * json_formatter.rs
 *
 * Copyright (C) 2025 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

use gettextrs::{gettext, pgettext};

use crate::core::json_utils;
use crate::core::options::{ToolOption, ToolOptions};
use crate::formatters::Formatter;

pub struct JsonFormatter;

impl Formatter for JsonFormatter {
    fn format(&self, text: &str, options: &ToolOptions) -> Result<String, String> {
        json_utils::format_json(text, options.indents() as u8).map_err(|e| {
            // Translator: {error} is the error message from the JSON parser.
            let tmpl = pgettext("error message", "Invalid JSON: {error}");
            tmpl.replace("{error}", &e)
        })
    }

    fn options(&self) -> Vec<ToolOption> {
        vec![ToolOption::indents(4)]
    }

    fn syntax_language(&self) -> Option<&'static str> {
        Some("json")
    }

    fn show_line_numbers(&self) -> bool {
        true
    }

    fn open_dialog_filter_extensions(&self) -> Option<&'static str> {
        Some(json_utils::FILE_EXTENSIONS)
    }

    fn action_button_label(&self) -> String {
        pgettext("verb/action", "Format").to_string()
    }

    fn text_area_title(&self) -> String {
        gettext("Type JSON Code Here").to_string()
    }
}
