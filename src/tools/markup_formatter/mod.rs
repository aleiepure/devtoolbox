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

mod markup_formatter;
use gettextrs::pgettext;
use markup_formatter::MarkupFormatter;

define_tool!(
    create: || FormatterView::new(Box::new(MarkupFormatter)).upcast(),
    id: "markup_formatter",
    title: pgettext("Tool Title", "Markup Formatter"),
    description: pgettext("Tool Description", "Format HTML, XML, and template documents"),
    sidebar_title: None,
    category: &ToolCategory::Formatters,
    keywords: [
        pgettext("Keyword", "pretty"),
        pgettext("Keyword", "indent"),
        pgettext("Keyword", "beautify"),
        pgettext("Keyword", "vue"),
        pgettext("Keyword", "svelte"),
        pgettext("Keyword", "jinja"),
        pgettext("Keyword", "mustache"),
        pgettext("Keyword", "astro"),
        pgettext("Keyword", "vento"),
        pgettext("Keyword", "angular"),
    ],
);
