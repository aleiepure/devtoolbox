/*
 * markup_formatter.rs
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

use gettextrs::{gettext, pgettext};
use markup_fmt::config::FormatOptions;
use markup_fmt::{format_text, Language};

use crate::formatters::{Formatter, FormatterChoice, FormatterOption, FormatterOptions};

pub struct MarkupFormatter;

impl Formatter for MarkupFormatter {
    fn format(&self, text: &str, options: &FormatterOptions) -> Result<String, String> {
        let language = language_from_choice(options.choice("language").unwrap_or("html"));

        let mut format_options = FormatOptions::default();
        format_options.layout.indent_width = options.indents() as usize;

        format_text(text, language, &format_options, |code, _| Ok(code.into())).map_err(|error| {
            let name = language_name(language);
            pgettext("error message", "Invalid {language}: {error}")
                .replace("{language}", &name)
                .replace("{error}", &error.to_string())
        })
    }

    fn options(&self) -> Vec<FormatterOption> {
        vec![
            FormatterOption::dropdown(
                "language",
                "translate",
                gettext("Language"),
                gettext("The markup language to use for formatting"),
                "html",
                vec![
                    FormatterChoice::new("html", "HTML".to_string()),
                    FormatterChoice::new("xml", "XML".to_string()),
                    FormatterChoice::new("vue", "Vue".to_string()),
                    FormatterChoice::new("svelte", "Svelte".to_string()),
                    FormatterChoice::new("astro", "Astro".to_string()),
                    FormatterChoice::new("angular", "Angular".to_string()),
                    FormatterChoice::new("jinja", "Jinja".to_string()),
                    FormatterChoice::new("vento", "Vento".to_string()),
                    FormatterChoice::new("mustache", "Mustache".to_string()),
                ],
            ),
            FormatterOption::indents(4),
        ]
    }

    fn syntax_language(&self) -> Option<&'static str> {
        Some("html")
    }

    fn syntax_language_for(&self, options: &FormatterOptions) -> Option<&'static str> {
        match options.choice("language").unwrap_or("html") {
            "astro" => Some("astro"),
            "xml" => Some("xml"),
            // Vue, Svelte, Angular, Jinja, Vento, and Mustache fallback to
            // HTML highlighting
            _ => Some("html"),
        }
    }

    fn show_line_numbers(&self) -> bool {
        true
    }

    fn open_dialog_filter_extensions(&self) -> Option<&'static str> {
        // Jinja also covers Twig/Nunjucks, Mustache also covers Handlebars
        Some("xml,html,htm,xhtml,svg,ui,vue,svelte,astro,jinja,j2,njk,twig,mustache,hbs")
    }

    fn action_button_label(&self) -> String {
        pgettext("verb/action", "Format").to_string()
    }

    fn text_area_title(&self) -> String {
        gettext("Type HTML Code Here").to_string()
    }

    fn text_area_title_for(&self, options: &FormatterOptions) -> String {
        let language = language_from_choice(options.choice("language").unwrap_or("html"));
        gettext("Type {language} Code Here")
            .replace("{language}", &language_name(language))
            .to_string()
    }
}

fn language_from_choice(choice: &str) -> Language {
    match choice {
        "xml" => Language::Xml,
        "vue" => Language::Vue,
        "svelte" => Language::Svelte,
        "astro" => Language::Astro,
        "angular" => Language::Angular,
        "jinja" => Language::Jinja,
        "vento" => Language::Vento,
        "mustache" => Language::Mustache,
        _ => Language::Html, // default to HTML
    }
}

fn language_name(language: Language) -> String {
    match language {
        Language::Html => "HTML".to_string(),
        Language::Xml => "XML".to_string(),
        Language::Vue => "Vue".to_string(),
        Language::Svelte => "Svelte".to_string(),
        Language::Astro => "Astro".to_string(),
        Language::Angular => "Angular".to_string(),
        Language::Jinja => "Jinja".to_string(),
        Language::Vento => "Vento".to_string(),
        Language::Mustache => "Mustache".to_string(),
    }
}
