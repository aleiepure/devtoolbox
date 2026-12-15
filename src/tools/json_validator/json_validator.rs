/*
 * json_validator.rs
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

use gettextrs::{gettext, ngettext};
use serde_json::Value;

use crate::core::json_utils::{self, JsonDialect};
use crate::validators::{SchemaValidator, ValidationReport};

const MAX_REPORTED_ERRORS: usize = 5;

pub struct JsonValidator;

impl JsonValidator {
    /// Turn a parser error into a one-line message
    fn json_error(context: &str, error: impl std::fmt::Display) -> String {
        format!("{context}: {error}")
    }
}

impl SchemaValidator for JsonValidator {
    fn validate(&self, document: &str, schema: &str) -> ValidationReport {
        let schema_value: Value = match json_utils::parse_single_value(schema) {
            Ok(value) => value,
            Err(error) => {
                return ValidationReport::schema_error(Self::json_error(
                    &gettext("Invalid JSON Schema"),
                    error,
                ))
            }
        };

        let validator = match jsonschema::validator_for(&schema_value) {
            Ok(validator) => validator,
            Err(error) => return ValidationReport::schema_error(error.to_string()),
        };

        let (dialect, documents) = match json_utils::parse_documents(document) {
            Ok(parsed) => parsed,
            Err(error) => {
                return ValidationReport::document_error(Self::json_error(
                    &gettext("Invalid JSON Document"),
                    error,
                ))
            }
        };

        let is_single = dialect == JsonDialect::Single;
        let mut errors: Vec<String> = Vec::new();

        for json_document in &documents {
            for error in validator.iter_errors(&json_document.value) {
                let path = error.instance_path().to_string();
                let mut message = String::new();

                if !is_single {
                    message.push_str(
                        // TRANSLATORS: line as in line of a document
                        &gettext("line {num}: ").replace("{num}", &json_document.line.to_string()),
                    );
                }
                if !path.is_empty() {
                    message.push_str(&format!("{path}: "));
                }
                message.push_str(&error.to_string());
                errors.push(message);
            }
        }

        if errors.is_empty() {
            let message = ngettext(
                "The document is valid against the provided schema.",
                "The document is valid against the provided schema.",
                is_single as u32,
            );
            return ValidationReport::valid(message.to_string());
        }

        let summary = ngettext(
            "The document does not match the provided schema (1 violation).",
            "The document is not valid against the provided schema ({count} violations).",
            errors.len() as u32,
        )
        .replace("{count}", &errors.len().to_string());

        let details = errors
            .iter()
            .take(MAX_REPORTED_ERRORS)
            .map(|error| format!("\t- {error}"))
            .collect::<Vec<String>>()
            .join("\n");

        ValidationReport::invalid(format!("{summary}\n{details}"))
    }

    fn document_label(&self) -> String {
        gettext("JSON Document").to_string()
    }

    fn schema_label(&self) -> String {
        gettext("JSON Schema").to_string()
    }

    fn document_syntax_language(&self) -> Option<&'static str> {
        Some("json")
    }

    fn schema_syntax_language(&self) -> Option<&'static str> {
        Some("json")
    }

    fn document_show_line_numbers(&self) -> bool {
        true
    }

    fn schema_show_line_numbers(&self) -> bool {
        true
    }

    fn document_extensions(&self) -> Option<&'static str> {
        Some(json_utils::FILE_EXTENSIONS)
    }

    fn schema_extensions(&self) -> Option<&'static str> {
        Some("json,jsonc")
    }
}
