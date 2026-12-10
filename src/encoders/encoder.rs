/*
 * encoder.rs
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

use gettextrs::{gettext, pgettext};

use crate::core::options::{ToolOption, ToolOptions};

/// Direction of an encoder conversion
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncoderDirection {
    Encode,
    Decode,
}

/// Shared behavior for all encoders
///
/// An encoder takes text and converts it in one direction, as selected by the
/// direction toggle in `EncoderView`. Tools may additionally expose options through
/// [`Encoder::Options`]; the direction toggle is injected by the view and must
/// not be declared as an option by the tool.
pub trait Encoder: Send + Sync {
    /// Convert `text` in `direction` using the options provided.
    ///
    /// On success returns the converted text; on failure returns a translated,
    /// user-facing error message shown on the input text area.
    fn convert(
        &self,
        text: &str,
        direction: EncoderDirection,
        options: &ToolOptions,
    ) -> Result<String, String>;

    /// Extra options shown below the direction toggle, in display order.
    /// Return an empty list to show only the direction toggle.
    fn options(&self) -> Vec<ToolOption> {
        Vec::new()
    }

    /// Title of the input text area
    fn input_title(&self) -> String {
        gettext("Input").to_string()
    }

    /// Title of the output text area
    fn output_title(&self) -> String {
        gettext("Output").to_string()
    }

    /// GTK sourceView language identifier for the input syntax highlighting.
    /// Set to `None` to disable syntax highlighting.
    fn input_syntax_language(&self) -> Option<&'static str> {
        None
    }

    /// GTK sourceView language identifier for the output syntax highlighting.
    /// Defaults to [`Encoder::input_syntax_language`].
    fn output_syntax_language(&self) -> Option<&'static str> {
        self.input_syntax_language()
    }

    /// GTK sourceView line numbers visibility for both text areas.
    fn show_line_numbers(&self) -> bool {
        false
    }

    /// Open dialog file extension filters for the input text area.
    /// Extensions are a comma-separated list, e.g. "json,css". Return `None`
    /// to disable extension filters and show all files.
    fn input_extensions(&self) -> Option<&'static str> {
        None
    }

    /// Label of the first direction toggle.
    fn encode_label(&self) -> String {
        pgettext("verb/action", "Encode").to_string()
    }

    /// Label of the second direction toggle.
    fn decode_label(&self) -> String {
        pgettext("verb/action", "Decode").to_string()
    }
}
