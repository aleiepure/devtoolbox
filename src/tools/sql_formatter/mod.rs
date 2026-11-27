/*
 * mod.rs
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
*/

use crate::define_tool;
use crate::formatters::FormatterView;
use crate::tools::macros::ToolCategory;
use gtk::prelude::*;

mod sql_formatter;
use gettextrs::pgettext;
use sql_formatter::SqlFormatter;

define_tool!(
    create: || FormatterView::new(Box::new(SqlFormatter)).upcast(),
    id: "sql_formatter",
    title: pgettext("Tool Title", "SQL Formatter"),
    description: pgettext("Tool Description", "Format SQL queries with proper indentation and structure."),
    sidebar_title: None,
    category: &ToolCategory::Formatters,
    keywords: [
        pgettext("Keyword", "pretty"),
        pgettext("Keyword", "beautify"),
        pgettext("Keyword", "parse"),
        pgettext("Keyword", "database"),
        pgettext("Keyword", "statement")
    ],
);
