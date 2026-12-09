/*
 * css_formatter.rs
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

use gettextrs::{gettext, pgettext};
use lightningcss::{
    printer::PrinterOptions,
    stylesheet::{MinifyOptions, ParserOptions, StyleSheet},
};
use malva::{
    config::{FormatOptions, LayoutOptions},
    Syntax,
};

use crate::formatters::{Formatter, FormatterChoice, FormatterOption, FormatterOptions};

pub struct CssFormatter;

impl Formatter for CssFormatter {
    fn format(&self, text: &str, options: &FormatterOptions) -> Result<String, String> {
        let syntax = options.choice("syntax").unwrap_or("css");

        match options.choice("mode").unwrap_or("format") {
            "minify" => minify(text),
            _ => pretty_print(text, syntax, options.indents()),
        }
    }

    fn options(&self) -> Vec<FormatterOption> {
        vec![
            FormatterOption::group(
                "mode",
                "horizontal-arrows-long-none",
                gettext("Mode"),
                gettext("Format the code or reduce it to its smallest form"),
                "format",
                vec![
                    FormatterChoice::new("format", gettext("Format")),
                    FormatterChoice::new("minify", gettext("Minify")),
                ],
            ),
            FormatterOption::dropdown(
                "syntax",
                "translate",
                gettext("Syntax"),
                gettext("The CSS syntax to use for formatting"),
                "css",
                vec![
                    FormatterChoice::new("css", "CSS".to_string()),
                    FormatterChoice::new("scss", "SCSS".to_string()),
                    FormatterChoice::new("less", "Less".to_string()),
                    FormatterChoice::new("sass", "Sass".to_string()),
                ],
            )
            .visible_when("mode", "format"),
            FormatterOption::indents(4).visible_when("mode", "format"),
        ]
    }

    fn syntax_language(&self) -> Option<&'static str> {
        Some("css")
    }

    fn syntax_language_for(&self, options: &FormatterOptions) -> Option<&'static str> {
        let syntax = match options.choice("mode").unwrap_or("format") {
            "minify" => "css",
            _ => options.choice("syntax").unwrap_or("css"),
        };

        match syntax {
            "scss" | "sass" => Some("scss"),
            "less" => Some("less"),
            _ => Some("css"), // default to CSS
        }
    }

    fn show_line_numbers(&self) -> bool {
        true
    }

    fn open_dialog_filter_extensions(&self) -> Option<&'static str> {
        Some("css,scss,less,sass")
    }

    fn action_button_label(&self) -> String {
        pgettext("verb/action", "Format").to_string()
    }

    fn action_button_label_for(&self, options: &FormatterOptions) -> String {
        match options.choice("mode").unwrap_or("format") {
            "minify" => pgettext("verb/action", "Minify"),
            _ => pgettext("verb/action", "Format"),
        }
        .to_string()
    }

    fn text_area_title(&self) -> String {
        gettext("Type CSS Code Here").to_string()
    }

    fn text_area_title_for(&self, options: &FormatterOptions) -> String {
        let syntax = match options.choice("mode").unwrap_or("format") {
            "minify" => "css",
            _ => options.choice("syntax").unwrap_or("css"),
        };

        gettext("Type {syntax} Code Here")
            .replace("{syntax}", &syntax_name(syntax))
            .to_string()
    }
}

fn invalid_css(syntax: &str, details: &str) -> String {
    pgettext("error message", "Invalid {language}: {error}")
        .replace("{language}", &syntax_name(syntax))
        .replace("{error}", details)
}

fn syntax_from_choice(choice: &str) -> Syntax {
    match choice {
        "scss" => Syntax::Scss,
        "less" => Syntax::Less,
        "sass" => Syntax::Sass,
        _ => Syntax::Css, // default to CSS
    }
}

fn syntax_name(choice: &str) -> String {
    match choice {
        "scss" => "SCSS".to_string(),
        "less" => "Less".to_string(),
        "sass" => "Sass".to_string(),
        _ => "CSS".to_string(), // default to CSS
    }
}

/// Pretty prints the `text` with malva's CSS parser
fn pretty_print(text: &str, syntax: &str, indent_width: u32) -> Result<String, String> {
    let format_options = FormatOptions {
        layout: LayoutOptions {
            indent_width: indent_width as usize,
            ..LayoutOptions::default()
        },
        ..FormatOptions::default()
    };

    malva::format_text(text, syntax_from_choice(syntax), &format_options)
        .map_err(|error| invalid_css(syntax, &error.to_string()))
}

// Minifies `text` with lightningcss`. Supports only plain CSS
fn minify(text: &str) -> Result<String, String> {
    let mut stylesheet = StyleSheet::parse(text, ParserOptions::default())
        .map_err(|error| invalid_css("css", &error.to_string()))?;

    stylesheet
        .minify(MinifyOptions::default())
        .map_err(|error| invalid_css("css", &error.to_string()))?;

    stylesheet
        .to_css(PrinterOptions {
            minify: true,
            ..PrinterOptions::default()
        })
        .map(|result| result.code)
        .map_err(|error| invalid_css("css", &error.to_string()))
}
