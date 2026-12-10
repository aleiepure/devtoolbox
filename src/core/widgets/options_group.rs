/*
 * options_group.rs
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

use adw::prelude::*;

use std::cell::RefCell;
use std::rc::Rc;

use crate::core::options::{ToolOption, ToolOptionKind, ToolOptionValue, ToolOptions};

/// Reusable builder for the options rows of a tool view.
///
/// A tool view hands this helper a `adw::PreferencesGroup`, the options declared
/// by the tool, and a changed callback. The helper creates one row per option,
/// keeps them in sync with `visible_when` rules, and can read the current values
/// back as [`ToolOptions`].
///
/// Not a widget itself, only manages rows inside a group the view already owns.

enum OptionRow {
    Switch(adw::SwitchRow),
    Spin(adw::SpinRow),
    Dropdown {
        row: adw::ComboRow,
        values: Vec<&'static str>,
    },
    Group {
        row: adw::ActionRow,
        group: adw::ToggleGroup,
        values: Vec<&'static str>,
    },
}

impl OptionRow {
    fn widget(&self) -> gtk::Widget {
        match self {
            Self::Switch(row) => row.clone().upcast(),
            Self::Spin(row) => row.clone().upcast(),
            Self::Dropdown { row, .. } => row.clone().upcast(),
            Self::Group { row, .. } => row.clone().upcast(),
        }
    }
}

struct OptionEntry {
    id: &'static str,
    row: OptionRow,
    visible_when: Option<(&'static str, &'static str)>,
}

/// Builds and owns the option rows added to a `PreferencesGroup`.
pub struct OptionsGroup {
    group: adw::PreferencesGroup,
    rows: RefCell<Vec<OptionEntry>>,
    on_change: Rc<dyn Fn()>,
}

impl OptionsGroup {
    /// Create an `OptionsGroup` and build a row for each option.
    ///
    /// `on_change` is called when the user changes any option value.
    pub fn new(
        group: adw::PreferencesGroup,
        options: Vec<ToolOption>,
        on_change: Rc<dyn Fn()>,
    ) -> Self {
        let this = Self {
            group,
            rows: RefCell::new(Vec::new()),
            on_change,
        };
        this.build(options);
        this
    }

    /// `true` if the tool declared no options
    pub fn is_empty(&self) -> bool {
        self.rows.borrow().is_empty()
    }

    /// Read the current value of every option row
    pub fn collect(&self) -> ToolOptions {
        let mut options = ToolOptions::new();

        for entry in self.rows.borrow().iter() {
            let value = match &entry.row {
                OptionRow::Switch(row) => ToolOptionValue::Switch(row.is_active()),
                OptionRow::Spin(row) => ToolOptionValue::Number(row.value().round() as u32),
                OptionRow::Dropdown { row, values } => {
                    let selected = row.selected() as usize;
                    ToolOptionValue::Choice(values.get(selected).copied().unwrap_or(""))
                }
                OptionRow::Group { group, values, .. } => {
                    let selected = group.active() as usize;
                    ToolOptionValue::Choice(values.get(selected).copied().unwrap_or(""))
                }
            };
            options.insert(entry.id, value);
        }
        options
    }

    /// Show or hide rows whose `visible_when` condition is not satisfied
    pub fn update_visibility(&self) {
        let options = self.collect();
        for entry in self.rows.borrow().iter() {
            let visible = match entry.visible_when {
                Some((id, value)) => options.choice(id) == Some(value),
                None => true,
            };
            entry.row.widget().set_visible(visible);
        }
    }

    fn build(&self, options: Vec<ToolOption>) {
        let mut rows: Vec<OptionEntry> = Vec::with_capacity(options.len());

        for option in options {
            let ToolOption {
                id,
                icon,
                title,
                description,
                kind,
                visible_when,
            } = option;

            debug_assert!(
                !rows.iter().any(|entry| entry.id == id),
                "Duplicate tool option id: {id}",
            );

            debug_assert!(
                visible_when.is_none_or(|(target, _)| rows.iter().any(|entry| entry.id == target)),
                "visible_when on {id} references unknown option",
            );

            let row = match kind {
                ToolOptionKind::Switch(value) => {
                    let row = adw::SwitchRow::builder()
                        .title(title)
                        .subtitle(description)
                        .active(value)
                        .build();
                    row.add_prefix(&gtk::Image::from_icon_name(icon));

                    let on_change = self.on_change.clone();
                    row.connect_active_notify(move |_| on_change());

                    OptionRow::Switch(row)
                }
                ToolOptionKind::Number {
                    value,
                    min,
                    max,
                    step,
                } => {
                    let adjustment = gtk::Adjustment::new(
                        value as f64,
                        min as f64,
                        max as f64,
                        step.max(1) as f64,
                        step.max(1) as f64 * 10.0,
                        0.0,
                    );

                    let row = adw::SpinRow::builder()
                        .title(title)
                        .subtitle(description)
                        .adjustment(&adjustment)
                        .build();
                    row.add_prefix(&gtk::Image::from_icon_name(icon));

                    let on_change = self.on_change.clone();
                    row.connect_value_notify(move |_| on_change());

                    OptionRow::Spin(row)
                }
                ToolOptionKind::Dropdown { value, choices } => {
                    let labels: Vec<&str> = choices.iter().map(|c| c.label.as_str()).collect();
                    let model = gtk::StringList::new(&labels);
                    let selected =
                        choices.iter().position(|c| c.value == value).unwrap_or(0) as u32;

                    let row = adw::ComboRow::builder()
                        .title(title)
                        .subtitle(description)
                        .model(&model)
                        .selected(selected)
                        .build();
                    row.add_prefix(&gtk::Image::from_icon_name(icon));

                    let on_change = self.on_change.clone();
                    row.connect_selected_notify(move |_| on_change());

                    let values = choices.into_iter().map(|c| c.value).collect::<Vec<_>>();

                    OptionRow::Dropdown { row, values }
                }
                ToolOptionKind::Group { value, choices } => {
                    let selected =
                        choices.iter().position(|c| c.value == value).unwrap_or(0) as u32;

                    let group = adw::ToggleGroup::builder()
                        .valign(gtk::Align::Center)
                        .build();

                    for choice in &choices {
                        let toggle = adw::Toggle::builder().label(&choice.label).build();
                        group.add(toggle);
                    }
                    group.set_active(selected);

                    let row = adw::ActionRow::builder()
                        .title(title)
                        .subtitle(description)
                        .activatable(false)
                        .build();
                    row.add_prefix(&gtk::Image::from_icon_name(icon));
                    row.add_suffix(&group);

                    let on_change = self.on_change.clone();
                    group.connect_active_notify(move |_| on_change());

                    let values = choices.into_iter().map(|c| c.value).collect::<Vec<_>>();

                    OptionRow::Group { row, group, values }
                }
            };

            self.group.add(&row.widget());
            rows.push(OptionEntry {
                id,
                row,
                visible_when,
            });
        }

        self.rows.replace(rows);
    }
}
