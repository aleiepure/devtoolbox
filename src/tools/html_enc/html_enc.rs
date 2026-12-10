/*
 * html_enc.rs
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

use gettextrs::gettext;

use crate::core::options::ToolOptions;
use crate::encoders::{Encoder, EncoderDirection};

pub struct HtmlEncoder;

impl Encoder for HtmlEncoder {
    fn convert(
        &self,
        text: &str,
        direction: EncoderDirection,
        _options: &ToolOptions,
    ) -> Result<String, String> {
        match direction {
            EncoderDirection::Encode => Ok(htmlescape::encode_minimal(text)),
            EncoderDirection::Decode => htmlescape::decode_html(text)
                .map_err(|_| gettext("Invalid HTML input. Check the syntax")),
        }
    }

    fn input_syntax_language(&self) -> Option<&'static str> {
        Some("html")
    }

    fn output_syntax_language(&self) -> Option<&'static str> {
        Some("html")
    }

    fn show_line_numbers(&self) -> bool {
        true
    }
}
