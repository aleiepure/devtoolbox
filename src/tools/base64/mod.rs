/*
 * mod.rs
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

use crate::define_tool;
use crate::encoders::EncoderView;
use crate::tools::macros::ToolCategory;
use gettextrs::pgettext;
use gtk::prelude::*;

mod base64;
use base64::Base64Encoder;

define_tool!(
    create: || EncoderView::new(Box::new(Base64Encoder)).upcast(),
    id: "base64",
    title: pgettext("Tool Title", "Base64 Encoder & Decoder"),
    description: pgettext("Tool Description", "Encode and decode text in Base64 format"),
    sidebar_title: Some(pgettext("Tool Sidebar Title", "Base64")),
    category: &ToolCategory::Encoders,
    keywords: [
        pgettext("Keyword", "string"),
        pgettext("Keyword", "text"),
        pgettext("Keyword", "data")
    ],
);
