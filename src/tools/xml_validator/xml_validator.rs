/*
 * xml_validator.rs
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

use gettextrs::{gettext, ngettext};

use crate::validators::{SchemaValidator, ValidationReport};

const MAX_REPORTED_ERRORS: usize = 5;

pub struct XmlValidator;

impl XmlValidator {
    /// Turn a parser error into a one-line message
    fn parse_error(context: &str, error: impl std::fmt::Display) -> String {
        format!("{context}: {error}")
    }
}

impl SchemaValidator for XmlValidator {
    fn validate(&self, document: &str, schema: &str) -> ValidationReport {
        let schema = match xmlschema::parse_schema(schema) {
            Ok(schema) => schema,
            Err(error) => {
                return ValidationReport::schema_error(Self::parse_error(
                    &gettext("Invalid XSD Schema"),
                    error,
                ))
            }
        };

        let document = match oxml::parse(document) {
            Ok(document) => document,
            Err(error) => {
                return ValidationReport::document_error(Self::parse_error(
                    &gettext("Invalid XML Document"),
                    error,
                ))
            }
        };

        let report = xmlschema::validate(&document, &schema);

        if report.is_valid() {
            return ValidationReport::valid(
                gettext("The document is valid against the provided schema").to_string(),
            );
        }

        let count = report.violations.len();

        let summary = ngettext(
            "The document does not match the provided schema (1 violation).",
            "The document is not valid against the provided schema ({count} violations).",
            count as u32,
        )
        .replace("{count}", &count.to_string());

        let details = report
            .violations
            .iter()
            .take(MAX_REPORTED_ERRORS)
            .map(|violation| {
                if violation.path.is_empty() {
                    format!("\t- {}", violation.message)
                } else {
                    format!("\t- {}: {}", violation.path, violation.message)
                }
            })
            .collect::<Vec<String>>()
            .join("\n");

        ValidationReport::invalid(format!("{summary}\n{details}"))
    }

    fn document_label(&self) -> String {
        gettext("XML Document").to_string()
    }

    fn schema_label(&self) -> String {
        gettext("XSD Schema").to_string()
    }

    fn document_syntax_language(&self) -> Option<&'static str> {
        Some("xml")
    }

    fn schema_syntax_language(&self) -> Option<&'static str> {
        Some("xml")
    }

    fn document_show_line_numbers(&self) -> bool {
        true
    }

    fn schema_show_line_numbers(&self) -> bool {
        true
    }

    fn document_extensions(&self) -> Option<&'static str> {
        Some("xml")
    }

    fn schema_extensions(&self) -> Option<&'static str> {
        Some("xsd")
    }
}
