/*
 * mod.rs
 *
 * Copyright (C) 2025 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
*/

use crate::define_tool;
use crate::formatters::FormatterView;
use crate::tools::macros::ToolCategory;
use gtk::prelude::*;

mod json_formatter;
use gettextrs::pgettext;
use json_formatter::JsonFormatter;

define_tool!(
    create: || FormatterView::new(Box::new(JsonFormatter)).upcast(),
    id: "json_formatter",
    title: pgettext("Tool Title", "JSON Formatter"),
    description: pgettext("Tool Description", "Format JSON data with proper indentation and structure."),
    sidebar_title: None, // Some(pgettext("Tool Sidebar Title", "JSON")),
    category: &ToolCategory::Formatters,
    keywords: [
        pgettext("Keyword", "pretty"),
        pgettext("Keyword", "indentation"),
        pgettext("Keyword", "beautify"),
        pgettext("Keyword", "parse"),
        pgettext("Keyword", "data"),
    ],
);
