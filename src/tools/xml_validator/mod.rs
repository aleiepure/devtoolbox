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

mod xml_validator;
use gettextrs::pgettext;
use xml_validator::XmlValidator;

define_tool!(
    create: || ValidatorView::new(Box::new(XmlValidator)).upcast(),
    id: "xml_validator",
    title: pgettext("Tool Title", "XML Schema Validator"),
    description: pgettext("Tool Description", "Validate a XML document against a XSD schema"),
    sidebar_title: None,
    category: &ToolCategory::Validators,
    keywords: [
        pgettext("Keyword", "markup"),
        pgettext("Keyword", "data"),
        pgettext("Keyword", "check"),
    ],
);
