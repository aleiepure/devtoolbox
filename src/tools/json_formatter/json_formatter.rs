/*
 * json_formatter.rs
 *
 * Copyright (C) 2025 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

use gettextrs::{gettext, pgettext};
use serde::Serialize;
use serde_json::{ser::PrettyFormatter, Serializer, Value};

use crate::core::options::{ToolOption, ToolOptions};
use crate::formatters::Formatter;

pub struct JsonFormatter;

impl Formatter for JsonFormatter {
    fn format(&self, text: &str, options: &ToolOptions) -> Result<String, String> {
        let value: Value = serde_json::from_str(text).map_err(|e| {
            // Translator: {error} is the error message from the JSON parser.
            let tmpl = pgettext("error message", "Invalid JSON: {error}");
            tmpl.replace("{error}", &e.to_string())
        })?;

        let indent = " ".repeat(options.indents() as usize);
        let mut buf = Vec::new();
        let formatter = PrettyFormatter::with_indent(indent.as_bytes());
        let mut serializer = Serializer::with_formatter(&mut buf, formatter);

        value
            .serialize(&mut serializer)
            .map_err(|e| e.to_string())?;

        String::from_utf8(buf).map_err(|e| e.to_string())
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
        Some("json")
    }

    fn action_button_label(&self) -> String {
        pgettext("verb/action", "Format").to_string()
    }

    fn text_area_title(&self) -> String {
        gettext("Type JSON Code Here").to_string()
    }
}
