/*
 * validator.rs
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

/// Result of validating a document against a schema.
///
/// Malformed inputs are reported via [`ValidationReport::document_error`] and
/// [`ValidationReport::schema_error`] respectively.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationOutcome {
    /// Document is valid
    Valid(String),
    /// Document violates the schema
    Invalid(String),
}

/// What a validator has to say about one `(document, schema)` pair.
///
/// A malformed schema produces a `schema_error` and no `outcome`. A schema
/// violation produces an `outcome` and no error.
#[derive(Debug, Clone, Default)]
pub struct ValidationReport {
    /// Shown as result to the user
    pub outcome: Option<ValidationOutcome>,
    /// Malformed or unparsable document, shown on the document text area
    pub document_error: Option<String>,
    /// Malformed or unparsable schema, shown on the schema text area
    pub schema_error: Option<String>,
}

impl ValidationReport {
    /// The document satisfies the schema
    pub fn valid(message: String) -> Self {
        Self {
            outcome: Some(ValidationOutcome::Valid(message)),
            ..Self::default()
        }
    }

    /// The document breaks the schema
    pub fn invalid(message: String) -> Self {
        Self {
            outcome: Some(ValidationOutcome::Invalid(message)),
            ..Self::default()
        }
    }

    /// The document is malformed/cannot be parsed
    pub fn document_error(message: String) -> Self {
        Self {
            document_error: Some(message),
            ..Self::default()
        }
    }

    /// The schema is malformed/cannot be parsed
    pub fn schema_error(message: String) -> Self {
        Self {
            schema_error: Some(message),
            ..Self::default()
        }
    }

    /// Nothing to report
    pub fn hidden() -> Self {
        Self::default()
    }
}

/// Shared behavior for all validators
pub trait SchemaValidator: Send + Sync {
    /// Title of the document text area
    fn document_label(&self) -> String;

    /// Title of the schema text area
    fn schema_label(&self) -> String;

    /// GTK sourceView language identifier for syntax highlighting in document text.
    /// Set to `None` to disable syntax highlighting.
    fn document_syntax_language(&self) -> Option<&'static str> {
        None
    }

    /// GTK sourceView language identifier for syntax highlighting in schema text.
    /// Set to `None` to disable syntax highlighting.
    fn schema_syntax_language(&self) -> Option<&'static str> {
        None
    }

    /// GTK sourceView line numbers visibility in document text area. Set to `true` to show line numbers,
    /// `false` to hide them.
    fn document_show_line_numbers(&self) -> bool {
        true
    }

    /// GTK sourceView line numbers visibility in schema text area. Set to `true` to show line numbers,
    /// `false` to hide them.
    fn schema_show_line_numbers(&self) -> bool {
        true
    }

    /// Open dialog file extension filter for the document. Comma-separated. Set
    /// to `None` to disable filtering and show all files.
    fn document_extensions(&self) -> Option<&'static str>;

    /// Open dialog file extension filter for the schema. Comma-separated. Set
    /// to `None` to disable filtering and show all files.
    fn schema_extensions(&self) -> Option<&'static str>;

    /// Validate `document` against `schema`. Returns a [`ValidationReport`]
    fn validate(&self, document: &str, schema: &str) -> ValidationReport;
}
