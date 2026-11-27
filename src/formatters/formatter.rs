/*
 * formatter.rs
 *
 * Copyright (C) 2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
*/

use std::collections::HashMap;

use gettextrs::gettext;

#[derive(Debug, Clone)]
pub struct FormatterChoice {
    /// identifier used by formatter function
    pub value: &'static str,
    /// Translated label, user-facing
    pub label: String,
}

impl FormatterChoice {
    pub fn new(value: &'static str, label: String) -> Self {
        Self { value, label }
    }
}

/// Controls for option editing.
#[derive(Debug, Clone)]
pub enum FormatterOptionKind {
    /// Rendered as `Adw.SwitchRow`
    Switch(bool),
    /// Rendered as `Adw.SpinRow`
    Number {
        value: u32,
        min: u32,
        max: u32,
        step: u32,
    },
    /// Rendered as `Adw.ComboRow`
    Dropdown {
        value: &'static str,
        choices: Vec<FormatterChoice>,
    },
}

/// Declarative description of a formatter option.
/// `FormatterView` renders one row per option and collects the values into
/// `FormatterOptions` before calling `Formatter::format`.
#[derive(Debug, Clone)]
pub struct FormatterOption {
    /// Identifier used to read the value at format time
    pub id: &'static str,
    /// Icon name shown in the row
    pub icon: &'static str,
    pub title: String,
    pub description: String,
    pub kind: FormatterOptionKind,
}

impl FormatterOption {
    pub fn switch(
        id: &'static str,
        icon: &'static str,
        title: String,
        description: String,
        value: bool,
    ) -> Self {
        Self {
            id,
            icon,
            title,
            description,
            kind: FormatterOptionKind::Switch(value),
        }
    }

    pub fn number(
        id: &'static str,
        icon: &'static str,
        title: String,
        description: String,
        value: u32,
        min: u32,
        max: u32,
        step: u32,
    ) -> Self {
        Self {
            id,
            icon,
            title,
            description,
            kind: FormatterOptionKind::Number {
                value,
                min,
                max,
                step,
            },
        }
    }

    pub fn dropdown(
        id: &'static str,
        icon: &'static str,
        title: String,
        description: String,
        value: &'static str,
        choices: Vec<FormatterChoice>,
    ) -> Self {
        Self {
            id,
            icon,
            title,
            description,
            kind: FormatterOptionKind::Dropdown { value, choices },
        }
    }

    /// Shared indents option for all formatters.
    pub fn indents(default: u32) -> Self {
        Self::number(
            "indents",
            "size-horizontally",
            gettext("Indents"),
            gettext("Number of spaces to use for indentation"),
            default,
            2,
            8,
            1,
        )
    }
}

/// Value of formatter option, as set in the UI
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormatterOptionValue {
    Switch(bool),
    Number(u32),
    Choice(&'static str),
}

/// Typed values of formatter options, keyed by ID
#[derive(Debug, Clone, Default)]
pub struct FormatterOptions {
    values: HashMap<&'static str, FormatterOptionValue>,
}

impl FormatterOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, id: &'static str, value: FormatterOptionValue) {
        self.values.insert(id, value);
    }

    /// State of a switch option. If missing is treated as `false`.
    pub fn switch(&self, id: &str) -> bool {
        matches!(
            self.values.get(id),
            Some(FormatterOptionValue::Switch(true))
        )
    }

    /// Value of a number option
    pub fn number(&self, id: &str) -> Option<u32> {
        match self.values.get(id) {
            Some(FormatterOptionValue::Number(n)) => Some(*n),
            _ => None,
        }
    }

    /// Selected value of a dropdown option
    pub fn choice(&self, id: &str) -> Option<&'static str> {
        match self.values.get(id) {
            Some(FormatterOptionValue::Choice(s)) => Some(*s),
            _ => None,
        }
    }

    pub fn indents(&self) -> u32 {
        self.number("indents").unwrap_or(4)
    }
}

/// Shared behavior for all formatters.
/// They take in text and return a formatted version of it.
pub trait Formatter: Send + Sync {
    /// Format `text` using the options provided.
    /// On success returns the formatted text, on failure returns a translated
    /// user-facing error message.
    fn format(&self, text: &str, options: &FormatterOptions) -> Result<String, String>;

    /// Options shown in the UI, in display order. Return an empty list to hide
    /// the group.
    fn options(&self) -> Vec<FormatterOption> {
        Vec::new()
    }

    /// GTK sourceView language identifier for syntax highlighting.
    /// Set to `None` to disable syntax highlighting.
    fn syntax_language(&self) -> Option<&'static str>;

    /// GTK sourceView line numbers visibility. Set to `true` to show line numbers,
    /// `false` to hide them.
    fn show_line_numbers(&self) -> bool;

    /// Open dialog file extension filters. Return `None` to disable file extension
    /// filters and show all files. Extensions are specified as a comma-separated
    /// list of extensions, e.g. "json,js,ts".
    fn open_dialog_filter_extensions(&self) -> Option<&'static str>;

    /// Label for the action button (shown in the text area toolbar).
    fn action_button_label(&self) -> String;

    /// Text area title
    fn text_area_title(&self) -> String;
}
