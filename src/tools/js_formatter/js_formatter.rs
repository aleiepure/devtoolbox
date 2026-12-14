/*
 * js_formatter.rs
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

use std::path::Path;

use dprint_plugin_typescript::configuration::ConfigurationBuilder;
use dprint_plugin_typescript::{format_text, FormatMemory, FormatTextOptions};
use gettextrs::{gettext, pgettext};
use oxc_allocator::Allocator;
use oxc_codegen::{Codegen, CodegenOptions};
use oxc_minifier::{CompressOptions, MangleOptions, Minifier, MinifierOptions};
use oxc_parser::Parser;
use oxc_span::SourceType;

use crate::core::options::{ToolOption, ToolOptionChoice, ToolOptions};
use crate::formatters::Formatter;

pub struct JsFormatter;

impl Formatter for JsFormatter {
    fn format(&self, text: &str, options: &ToolOptions) -> Result<String, String> {
        let language = options.choice("language").unwrap_or("js");

        match options.choice("mode").unwrap_or("format") {
            "minify" => minify(text, language, options.switch("mangle")),
            _ => pretty_print(text, language, options.indents()),
        }
    }

    fn options(&self) -> Vec<ToolOption> {
        vec![
            ToolOption::group(
                "mode",
                "horizontal-arrows",
                gettext("Mode"),
                gettext("Format the code or reduce it to its smallest form"),
                "format",
                vec![
                    ToolOptionChoice::new("format", gettext("Format")),
                    ToolOptionChoice::new("minify", gettext("Minify")),
                ],
            ),
            ToolOption::dropdown(
                "language",
                "translate",
                gettext("Language"),
                gettext("The JavaScript dialect to use for formatting/minifying"),
                "js",
                vec![
                    ToolOptionChoice::new("js", "JavaScript".to_string()),
                    ToolOptionChoice::new("ts", "TypeScript".to_string()),
                    ToolOptionChoice::new("jsx", "JSX".to_string()),
                    ToolOptionChoice::new("tsx", "TSX".to_string()),
                ],
            ),
            ToolOption::switch(
                "mangle",
                "symbols",
                gettext("Mangle names"),
                gettext("Rename variables and functions to shorter names"),
                true,
            )
            .visible_when("mode", "minify"),
            ToolOption::indents(4).visible_when("mode", "format"),
        ]
    }

    fn syntax_language(&self) -> Option<&'static str> {
        Some("js")
    }

    fn syntax_language_for(&self, options: &ToolOptions) -> Option<&'static str> {
        match options.choice("language").unwrap_or("js") {
            "ts" | "tsx" => Some("typescript"),
            "jsx" => Some("jsx"),
            _ => Some("js"),
        }
    }

    fn show_line_numbers(&self) -> bool {
        true
    }

    fn open_dialog_filter_extensions(&self) -> Option<&'static str> {
        Some("js,mjs,cjs,jsx,ts,tsx")
    }

    fn action_button_label(&self) -> String {
        pgettext("verb/action", "Format").to_string()
    }

    fn action_button_label_for(&self, options: &ToolOptions) -> String {
        match options.choice("mode").unwrap_or("format") {
            "minify" => pgettext("verb/action", "Minify"),
            _ => pgettext("verb/action", "Format"),
        }
        .to_string()
    }

    fn text_area_title(&self) -> String {
        gettext("Type JavaScript Code Here").to_string()
    }

    fn text_area_title_for(&self, options: &ToolOptions) -> String {
        match options.choice("language").unwrap_or("js") {
            "ts" => gettext("Type TypeScript Code Here"),
            "jsx" => gettext("Type JSX Code Here"),
            "tsx" => gettext("Type TSX Code Here"),
            _ => gettext("Type JavaScript Code Here"),
        }
    }
}

fn invalid_js(details: &str) -> String {
    pgettext("error message", "Invalid JavaScript: {error}").replace("{error}", details)
}

/// Pretty prints the `text` with dprint's TypeScript plugin
fn pretty_print(text: &str, language: &str, indent_width: u32) -> Result<String, String> {
    let filename = match language {
        "ts" => "file.ts",
        "jsx" => "file.jsx",
        "tsx" => "file.tsx",
        _ => "file.js",
    };

    let config = ConfigurationBuilder::new()
        .indent_width(indent_width as u8)
        .line_width(120)
        .build();

    let memory = FormatMemory::new();

    let result = format_text(FormatTextOptions {
        path: Path::new(filename),
        extension: None,
        text: text.into(),
        config: &config,
        external_formatter: None,
        memory: &memory,
    });

    match result {
        Ok(Some(formatted)) => Ok(formatted),
        Ok(None) => Ok(text.to_string()), // No changes needed
        Err(e) => Err(invalid_js(&e.to_string())),
    }
}

/// Minifies `text` using oxc
fn minify(text: &str, language: &str, mangle: bool) -> Result<String, String> {
    let source_type = match language {
        "ts" => SourceType::ts(),
        "jsx" => SourceType::jsx(),
        "tsx" => SourceType::tsx(),
        _ => SourceType::mjs(),
    };

    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, text, source_type).parse();

    if let Some(diagnostic) = parsed.diagnostics.first() {
        return Err(invalid_js(&diagnostic.to_string()));
    }

    let mut program = parsed.program;

    let minifier_options = MinifierOptions {
        mangle: mangle.then(MangleOptions::default),
        compress: Some(CompressOptions::safest()),
        ..MinifierOptions::default()
    };
    let minifier_return = Minifier::new(minifier_options).minify(&allocator, &mut program);

    Ok(Codegen::new()
        .with_options(CodegenOptions::minify())
        .with_scoping(minifier_return.scoping)
        .build(&program)
        .code)
}
