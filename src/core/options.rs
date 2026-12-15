/*
 * options.rs
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

/// Declarative option model shared by formatters and encoders
///
/// A tool describes its options as [`ToolOption`] values. `OptionsGroup` widget
/// then renders one row per option and collects the values into [`ToolOptions`]
/// before handing them to the tool implementation.
use std::collections::HashMap;

use gettextrs::gettext;

/// Option choice for dropdowns and groups
#[derive(Debug, Clone)]
pub struct ToolOptionChoice {
    /// identifier used by the tool implementation
    pub value: &'static str,
    /// Translated, user-facing label
    pub label: String,
}

impl ToolOptionChoice {
    pub fn new(value: &'static str, label: String) -> Self {
        Self { value, label }
    }
}

/// Controls for option editing.
#[derive(Debug, Clone)]
pub enum ToolOptionKind {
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
        choices: Vec<ToolOptionChoice>,
    },
    /// Rendered as linked `Adw.ToggleGroup` in an `Adw.ActionRow`
    Group {
        value: &'static str,
        choices: Vec<ToolOptionChoice>,
    },
}

/// Declarative description of a tool option.
/// The options group renders one row per option and collects the values into
/// [`ToolOptions`] before calling the tool.
#[derive(Debug, Clone)]
pub struct ToolOption {
    /// Identifier used to read the value at run time
    pub id: &'static str,
    /// Icon name shown in the row
    pub icon: &'static str,
    pub title: String,
    pub description: String,
    pub kind: ToolOptionKind,
    /// Show this option only when another holds a given value (option ID, value).
    /// If `None` the option is always visible.
    pub visible_when: Option<(&'static str, &'static str)>,
}

impl ToolOption {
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
            kind: ToolOptionKind::Switch(value),
            visible_when: None,
        }
    }

    #[allow(clippy::too_many_arguments)]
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
            kind: ToolOptionKind::Number {
                value,
                min,
                max,
                step,
            },
            visible_when: None,
        }
    }

    pub fn dropdown(
        id: &'static str,
        icon: &'static str,
        title: String,
        description: String,
        value: &'static str,
        choices: Vec<ToolOptionChoice>,
    ) -> Self {
        Self {
            id,
            icon,
            title,
            description,
            kind: ToolOptionKind::Dropdown { value, choices },
            visible_when: None,
        }
    }

    pub fn group(
        id: &'static str,
        icon: &'static str,
        title: String,
        description: String,
        value: &'static str,
        choices: Vec<ToolOptionChoice>,
    ) -> Self {
        Self {
            id,
            icon,
            title,
            description,
            kind: ToolOptionKind::Group { value, choices },
            visible_when: None,
        }
    }

    /// Show this option only while `id` currently has `value`.
    /// Rows are re-evaluated on every option change.
    pub fn visible_when(mut self, id: &'static str, value: &'static str) -> Self {
        self.visible_when = Some((id, value));
        self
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

/// Value of tool option, as set in the UI
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolOptionValue {
    Switch(bool),
    Number(u32),
    Choice(&'static str),
}

/// Typed values of tool options, keyed by ID
#[derive(Debug, Clone, Default)]
pub struct ToolOptions {
    values: HashMap<&'static str, ToolOptionValue>,
}

impl ToolOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, id: &'static str, value: ToolOptionValue) {
        self.values.insert(id, value);
    }

    /// State of a switch option. If missing is treated as `false`.
    pub fn switch(&self, id: &str) -> bool {
        matches!(self.values.get(id), Some(ToolOptionValue::Switch(true)))
    }

    /// Value of a number option
    pub fn number(&self, id: &str) -> Option<u32> {
        match self.values.get(id) {
            Some(ToolOptionValue::Number(n)) => Some(*n),
            _ => None,
        }
    }

    /// Selected value of a dropdown option
    pub fn choice(&self, id: &str) -> Option<&'static str> {
        match self.values.get(id) {
            Some(ToolOptionValue::Choice(s)) => Some(*s),
            _ => None,
        }
    }

    pub fn indents(&self) -> u32 {
        self.number("indents").unwrap_or(4)
    }
}
