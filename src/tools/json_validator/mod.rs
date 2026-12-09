/*
 * mod.rs
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

use crate::define_tool;
use crate::tools::macros::ToolCategory;
use crate::validators::ValidatorView;
use gtk::prelude::*;

mod json_validator;
use gettextrs::pgettext;
use json_validator::JsonValidator;

define_tool!(
    create: || ValidatorView::new(Box::new(JsonValidator)).upcast(),
    id: "json_validator",
    title: pgettext("Tool Title", "JSON Schema Validator"),
    description: pgettext("Tool Description", "Validate a JSON document against a JSON Schema"),
    sidebar_title: None,
    category: &ToolCategory::Validators,
    keywords: [
        pgettext("Keyword", "check"),
        pgettext("Keyword", "data"),
    ],
);
