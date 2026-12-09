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

mod css_formatter;
use css_formatter::CssFormatter;
use gettextrs::pgettext;

define_tool!(
    create: || FormatterView::new(Box::new(CssFormatter)).upcast(),
    id: "css_formatter",
    title: pgettext("Tool Title", "CSS Formatter/Minifier"),
    description: pgettext("Tool Description", "Format and minify CSS code"),
    sidebar_title: None,
    category: &ToolCategory::Formatters,
    keywords: [
        pgettext("Keyword", "pretty"),
        pgettext("Keyword", "indent"),
        pgettext("Keyword", "beautify"),
        pgettext("Keyword", "stylesheet"),
        pgettext("Keyword", "compress"),
        pgettext("Keyword", "reduce"),
        "scss".to_string(),
        "less".to_string(),
        "sass".to_string(),
    ],
);
