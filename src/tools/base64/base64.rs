/*
 * base64.rs
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

use base64::engine::general_purpose::{STANDARD, URL_SAFE};
use base64::prelude::*;
use gettextrs::gettext;

use crate::core::options::{ToolOption, ToolOptions};
use crate::encoders::{Encoder, EncoderDirection};

pub struct Base64Encoder;

impl Encoder for Base64Encoder {
    fn convert(
        &self,
        text: &str,
        direction: EncoderDirection,
        options: &ToolOptions,
    ) -> Result<String, String> {
        let url_safe = options.switch("url_safe");

        match direction {
            EncoderDirection::Encode => Ok(encode(text, url_safe)),
            EncoderDirection::Decode => decode(text, url_safe),
        }
    }

    fn options(&self) -> Vec<ToolOption> {
        vec![ToolOption::switch(
            "url_safe",
            "chain-link",
            gettext("URL Safe"),
            gettext("Use URL and filename safe alphabet"),
            false,
        )]
    }
}

fn encode(text: &str, url_safe: bool) -> String {
    if url_safe {
        URL_SAFE.encode(text)
    } else {
        STANDARD.encode(text)
    }
}

fn decode(text: &str, url_safe: bool) -> Result<String, String> {
    let result = if url_safe {
        URL_SAFE.decode(text)
    } else {
        STANDARD.decode(text)
    };

    result
        .map(|bytes| String::from_utf8_lossy(&bytes).to_string())
        .map_err(|_| gettext("Invalid Base64 input"))
}
