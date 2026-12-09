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

mod js_formatter;
use gettextrs::pgettext;
use js_formatter::JsFormatter;

define_tool!(
    create: || FormatterView::new(Box::new(JsFormatter)).upcast(),
    id: "js_formatter",
    title: pgettext("Tool Title", "JavaScript Formatter/Minifier"),
    description: pgettext("Tool Description", "Format or minify JavaScript code"),
    sidebar_title: None,
    category: &ToolCategory::Formatters,
    keywords: [
        "js".to_string(),
        pgettext("Keyword", "pretty"),
        pgettext("Keyword", "indent"),
        pgettext("Keyword", "beautify"),
        pgettext("Keyword", "minify"),
        pgettext("Keyword", "code"),
        pgettext("Keyword", "compress"),
        pgettext("Keyword", "reduce"),
        "typescript".to_string(),
        "ts".to_string(),
    ],
);
