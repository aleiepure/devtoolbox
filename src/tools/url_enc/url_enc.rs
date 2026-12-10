/*
 * url_enc.rs
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

use gettextrs::gettext;
use pct_str::{PctStr, PctString, UriReserved};

use crate::core::options::ToolOptions;
use crate::encoders::{Encoder, EncoderDirection};

pub struct UrlEncoder;

impl Encoder for UrlEncoder {
    fn convert(
        &self,
        text: &str,
        direction: EncoderDirection,
        _options: &ToolOptions,
    ) -> Result<String, String> {
        match direction {
            EncoderDirection::Encode => {
                let encoded = PctString::encode(text.chars(), UriReserved::Any);
                Ok(encoded.to_string())
            }
            EncoderDirection::Decode => PctStr::new(text)
                .map(PctStr::decode)
                .map_err(|_| gettext("Invalid URL-encoded input. Check the percent escapes")),
        }
    }
}
