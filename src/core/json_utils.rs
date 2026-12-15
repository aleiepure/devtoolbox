/*
 * json_utils.rs
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

/// Shared JSON, JSONC and JSONL handling
///
/// JSONC can contain comments and trailing commas
/// JSONL is one JSON document per non-empty line
use std::path::Path;

use dprint_plugin_json::{
    configuration::ConfigurationBuilder, format_text as dprint_format_text, FormatMemory,
};
use gettextrs::gettext;
use jsonc_parser::parse_to_serde_value;
use serde_json::Value;

// How a JSON input was written
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JsonDialect {
    /// Single JSON or JSONC document
    Single,
    /// Newline-delimited JSON (JSONL)
    Lines,
}

/// Parsed document and line where it starts
#[derive(Debug, Clone)]
pub struct JsonDocument {
    pub line: usize,
    pub value: Value,
}

/// File extensions for JSON documents
pub const FILE_EXTENSIONS: &str = "json,jsonc,jsonl,ndjson";

/// Parse a JSON or JSONC document
pub fn parse_single_value(text: &str) -> Result<Value, String> {
    let text = text.trim();
    if text.is_empty() {
        return Err(gettext("Input is empty"));
    }

    parse_to_serde_value::<Value>(text, &Default::default()).map_err(|e| e.to_string())
}

/// Parse `text` as one JSON/JSONC document or as JSONL
pub fn parse_documents(text: &str) -> Result<(JsonDialect, Vec<JsonDocument>), String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(gettext("Input is empty"));
    }

    match parse_to_serde_value::<Value>(trimmed, &Default::default()) {
        Ok(value) => Ok((JsonDialect::Single, vec![JsonDocument { line: 1, value }])),
        Err(single_error) => {
            let lines: Vec<(usize, &str)> = text
                .lines()
                .enumerate()
                .filter(|(_, line)| !line.trim().is_empty())
                .collect();

            if lines.len() >= 2 {
                let mut documents = Vec::with_capacity(lines.len());
                let mut all_valid = true;

                for (index, line) in &lines {
                    match parse_to_serde_value::<Value>(line.trim(), &Default::default()) {
                        Ok(value) => documents.push(JsonDocument {
                            line: index + 1,
                            value,
                        }),
                        Err(_) => {
                            all_valid = false;
                            break;
                        }
                    }
                }

                if all_valid {
                    return Ok((JsonDialect::Lines, documents));
                }
            }

            Err(single_error.to_string())
        }
    }
}

/// Parse JSON, JSONC, or JSONL into a single value.
/// JSONL is represented as an array of documents
pub fn parse_value(text: &str) -> Result<Value, String> {
    let (dialect, documents) = parse_documents(text)?;

    match dialect {
        JsonDialect::Single => Ok(documents
            .into_iter()
            .next()
            .expect("Single document is always present")
            .value),
        JsonDialect::Lines => Ok(Value::Array(
            documents.into_iter().map(|doc| doc.value).collect(),
        )),
    }
}

/// Format JSON, JSONC, or JSONL
/// Comments and trailing commas are preserved, JSONL is formatted one document
/// per line
pub fn format_json(text: &str, indent_width: u8) -> Result<String, String> {
    let indent_width = indent_width.max(1);
    let memory = FormatMemory::new();

    // JSONL: each value is independent, keep it on one line
    if let Some(lines) = jsonl_lines(text) {
        let config = ConfigurationBuilder::new()
            .indent_width(indent_width)
            .use_tabs(false)
            .line_width(1_000_000)
            .prefer_single_line(true)
            .build();

        let mut output = String::new();

        for (_, line) in lines {
            let formatted =
                dprint_format_text(Path::new("document.jsonc"), line.trim(), &config, &memory)
                    .map_err(|e| e.to_string())?
                    .unwrap_or_else(|| line.trim().to_string());

            if !output.is_empty() {
                output.push('\n');
            }
            output.push_str(trim_trailing_newlines(&formatted));
        }

        return Ok(output);
    }

    // JSON or JSONC
    let config = ConfigurationBuilder::new()
        .indent_width(indent_width)
        .use_tabs(false)
        .line_width(1_000_000)
        .build();

    let formatted = dprint_format_text(Path::new("document.jsonc"), text, &config, &memory)
        .map_err(|e| e.to_string())?
        .unwrap_or_else(|| text.to_string());

    Ok(trim_trailing_newlines(&formatted).to_string())
}

/// Return non-empty lines when `text` is treated as JSONL
fn jsonl_lines(text: &str) -> Option<Vec<(usize, &str)>> {
    let trimmed = text.trim();

    if trimmed.is_empty() || parse_to_serde_value::<Value>(trimmed, &Default::default()).is_ok() {
        return None;
    }

    let lines: Vec<(usize, &str)> = text
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .collect();

    if lines.len() < 2 {
        return None;
    }

    let all_valid = lines
        .iter()
        .all(|(_, line)| parse_to_serde_value::<Value>(line.trim(), &Default::default()).is_ok());

    all_valid.then_some(lines)
}

fn trim_trailing_newlines(text: &str) -> &str {
    text.trim_end_matches(['\n', '\r'])
}
