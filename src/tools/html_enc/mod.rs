/*
 * mod.rs
 *
 * Copyright (C) 2025 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

use crate::define_tool;
use crate::encoders::EncoderView;
use crate::tools::macros::ToolCategory;
use gettextrs::pgettext;
use gtk::prelude::*;

mod html_enc;
use html_enc::HtmlEncoder;

define_tool!(
    create: || EncoderView::new(Box::new(HtmlEncoder)).upcast(),
    id: "html_enc",
    title: pgettext("Tool Title", "HTML Encoder & Decoder"),
    description: pgettext("Tool Description", "Encode and decode special characters in HTML"),
    sidebar_title: Some(pgettext("Tool Sidebar Title", "HTML")),
    category: &ToolCategory::Encoders,
    keywords: [
        pgettext("Keyword", "escape"),
        pgettext("Keyword", "markup"),
        pgettext("Keyword", "text"),
        pgettext("Keyword", "website")
    ],
);
