/*
 * sql_formatter.rs
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

use gettextrs::{gettext, pgettext};
use sqlformat::{Dialect, FormatOptions, Indent, QueryParams};

use crate::formatters::{Formatter, FormatterChoice, FormatterOption, FormatterOptions};

pub struct SqlFormatter;

impl Formatter for SqlFormatter {
    fn format(&self, text: &str, options: &FormatterOptions) -> Result<String, String> {
        let indents = options.indents().clamp(1, u8::MAX as u32) as u8;

        let dialect = match options.choice("dialect") {
            Some("postgresql") => Dialect::PostgreSql,
            Some("sqlserver") => Dialect::SQLServer,
            _ => Dialect::Generic, // default dialect
        };

        let format_options = FormatOptions {
            indent: Indent::Spaces(indents),
            uppercase: options.switch("uppercase").then_some(true),
            dialect,
            ..FormatOptions::default()
        };

        // sqlformat is best-effort and doesn't return errors
        Ok(sqlformat::format(text, &QueryParams::None, &format_options))
    }

    fn options(&self) -> Vec<FormatterOption> {
        vec![
            FormatterOption::dropdown(
                "dialect",
                "translate",
                gettext("Dialect"),
                gettext("The SQL dialect to use for formatting"),
                "generic",
                vec![
                    FormatterChoice::new("generic", gettext("Generic")),
                    FormatterChoice::new("postgresql", "PostgreSQL".to_string()),
                    FormatterChoice::new("sqlserver", "SQL Server".to_string()),
                ],
            ),
            FormatterOption::switch(
                "uppercase",
                "uppercase",
                gettext("Uppercase"),
                gettext("Reserved keywords in uppercase"),
                false,
            ),
            FormatterOption::indents(4),
        ]
    }

    fn syntax_language(&self) -> Option<&'static str> {
        Some("sql")
    }

    fn show_line_numbers(&self) -> bool {
        true
    }

    fn open_dialog_filter_extensions(&self) -> Option<&'static str> {
        Some("sql,ddl,dml,dql,dcl,tcl")
    }

    fn action_button_label(&self) -> String {
        pgettext("verb/action", "Format").to_string()
    }

    fn text_area_title(&self) -> String {
        gettext("Type SQL Code Here").to_string()
    }
}
