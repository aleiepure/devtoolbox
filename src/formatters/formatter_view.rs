/*
 * formatter_view.rs
 *
 * Copyright (C) 2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

use adw::prelude::{ActionRowExt, ComboRowExt, PreferencesGroupExt};
use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::prelude::*;
use gtk::{gio, glib, CompositeTemplate};

use std::cell::RefCell;
use std::sync::Arc;

use crate::core::widgets::TextArea;
use crate::formatters::{
    Formatter, FormatterOption, FormatterOptionKind, FormatterOptionValue, FormatterOptions,
};

mod imp {

    use super::*;

    /// Dynamically built option row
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

    #[derive(Default, CompositeTemplate)]
    #[template(resource = "/me/iepure/devtoolbox/formatters/formatter_view.ui")]
    pub struct FormatterView {
        // Template widgets
        #[template_child]
        toast_overlay: TemplateChild<adw::ToastOverlay>,
        #[template_child]
        options_group: TemplateChild<adw::PreferencesGroup>,
        #[template_child]
        text_area: TemplateChild<TextArea>,

        // Formatter
        pub formatter: RefCell<Option<Arc<dyn Formatter>>>,

        // Dynamically created option rows, with id of the option they edit
        option_rows: RefCell<Vec<OptionEntry>>,

        // Generation counter used to discard outdated formatting results
        generation: RefCell<u64>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for FormatterView {
        const NAME: &'static str = "FormatterView";
        type Type = super::FormatterView;
        type ParentType = adw::Bin;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
            klass.bind_template_callbacks();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    #[gtk::template_callbacks]
    impl FormatterView {
        /// Configure the view from the given formatter.
        /// Called once in `FormatterView::new()`.
        pub fn configure(&self) {
            let options = {
                let formatter = self.formatter.borrow();
                let formatter = formatter
                    .as_ref()
                    .expect("Formatter must be set on FormatterView");

                self.text_area
                    .set_show_line_numbers(formatter.show_line_numbers());

                if let Some(extensions) = formatter.open_dialog_filter_extensions() {
                    self.text_area.set_filter_custom_files(true);
                    let extensions: glib::StrV = extensions
                        .split(',')
                        .map(|s| glib::GString::from(s.trim()))
                        .collect();
                    self.text_area.set_filter_custom_file_extensions(extensions);
                } else {
                    self.text_area.set_filter_custom_files(false);
                }

                formatter.options()
            };

            self.build_option_rows(options);

            self.update_rows_visibility();
            self.update_option_dependent_state();
        }

        /// Build a row for each option declared by the formatter.
        fn build_option_rows(&self, options: Vec<FormatterOption>) {
            self.options_group.set_visible(!options.is_empty());

            let mut rows: Vec<OptionEntry> = Vec::with_capacity(options.len());

            for option in options {
                let FormatterOption {
                    id,
                    icon,
                    title,
                    description,
                    kind,
                    visible_when,
                } = option;

                debug_assert!(
                    !rows.iter().any(|entry| entry.id == id),
                    "Duplicate formatter option id: {id}"
                );

                debug_assert!(
                    visible_when.is_none_or(|(target, _)| rows.iter().any(|e| e.id == target)),
                    "visible_when on '{id}' references unknown option"
                );

                let row = match kind {
                    FormatterOptionKind::Switch(value) => {
                        let row = adw::SwitchRow::builder()
                            .title(title)
                            .subtitle(description)
                            .active(value)
                            .build();
                        row.add_prefix(&gtk::Image::from_icon_name(icon));

                        let obj = self.obj().downgrade();
                        row.connect_active_notify(move |_| {
                            if let Some(obj) = obj.upgrade() {
                                obj.imp().format_text();
                            }
                        });

                        OptionRow::Switch(row)
                    }
                    FormatterOptionKind::Number {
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

                        let obj = self.obj().downgrade();
                        row.connect_value_notify(move |_| {
                            if let Some(obj) = obj.upgrade() {
                                obj.imp().format_text();
                            }
                        });

                        OptionRow::Spin(row)
                    }
                    FormatterOptionKind::Dropdown { value, choices } => {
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

                        let obj = self.obj().downgrade();
                        row.connect_selected_notify(move |_| {
                            if let Some(obj) = obj.upgrade() {
                                obj.imp().format_text();
                            }
                        });

                        let values = choices.into_iter().map(|c| c.value).collect::<Vec<_>>();

                        OptionRow::Dropdown { row, values }
                    }
                    FormatterOptionKind::Group { value, choices } => {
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

                        let obj = self.obj().downgrade();
                        group.connect_active_notify(move |_| {
                            if let Some(obj) = obj.upgrade() {
                                obj.imp().format_text();
                            }
                        });

                        let values = choices.into_iter().map(|c| c.value).collect::<Vec<_>>();

                        OptionRow::Group { row, group, values }
                    }
                };

                self.options_group.add(&row.widget());
                rows.push(OptionEntry {
                    id,
                    row,
                    visible_when,
                });
            }

            self.option_rows.replace(rows);
        }

        /// Read the current value of every option row
        fn collect_options(&self) -> FormatterOptions {
            let mut options = FormatterOptions::new();

            for entry in self.option_rows.borrow().iter() {
                let value = match &entry.row {
                    OptionRow::Switch(row) => FormatterOptionValue::Switch(row.is_active()),
                    OptionRow::Spin(row) => {
                        FormatterOptionValue::Number(row.value().round() as u32)
                    }
                    OptionRow::Dropdown { row, values } => {
                        let selected = row.selected() as usize;
                        FormatterOptionValue::Choice(values.get(selected).copied().unwrap_or(""))
                    }
                    OptionRow::Group { group, values, .. } => {
                        let selected = group.active() as usize;
                        FormatterOptionValue::Choice(values.get(selected).copied().unwrap_or(""))
                    }
                };
                options.insert(entry.id, value);
            }
            options
        }

        // Show or hide rows whose `visible_when` condition is not satisfied
        fn update_rows_visibility(&self) {
            let options = self.collect_options();
            for entry in self.option_rows.borrow().iter() {
                let visible = match entry.visible_when {
                    Some((id, value)) => options.choice(id) == Some(value),
                    None => true,
                };
                entry.row.widget().set_visible(visible);
            }
        }

        /// Keep option-dependent state in sync with the current option values
        fn update_option_dependent_state(&self) {
            let formatter = self.formatter.borrow().clone();
            let options = self.collect_options();
            if let Some(formatter) = formatter {
                self.text_area
                    .set_action_button_label(formatter.action_button_label_for(&options));
                self.text_area
                    .set_title(formatter.text_area_title_for(&options));

                let language = formatter.syntax_language_for(&options);
                match language {
                    Some(lang) => {
                        self.text_area.set_highlight_syntax(true);
                        self.text_area.set_language(lang);
                    }
                    None => self.text_area.set_highlight_syntax(false),
                }
            }
        }

        // Action button clicked
        #[template_callback]
        fn on_signal_action_clicked_text_area(&self) {
            self.format_text();
        }

        // Text area was cleared by the user
        #[template_callback]
        fn on_signal_cleared_text_area(&self) {
            *self.generation.borrow_mut() += 1;
            self.text_area.set_working(false);
            self.text_area.set_error(false);
        }

        // Text area emitted an error
        #[template_callback]
        fn on_signal_error_text_area(&self, error_message: String) {
            let toast = adw::Toast::builder().title(error_message).build();
            self.toast_overlay.add_toast(toast);
        }

        fn format_text(&self) {
            let Some(formatter) = self.formatter.borrow().clone() else {
                return;
            };

            // An option changed or action was pressed
            self.update_rows_visibility();
            self.update_option_dependent_state();

            let text = self.text_area.text();
            if text.is_empty() {
                return;
            }

            let options = self.collect_options();
            let generation = {
                let mut gen = self.generation.borrow_mut();
                *gen += 1;
                *gen
            };

            self.text_area.set_working(true);
            self.text_area.set_error(false);

            let obj = self.obj().downgrade();
            glib::spawn_future_local(async move {
                let result = gio::spawn_blocking(move || formatter.format(&text, &options)).await;

                let Some(obj) = obj.upgrade() else {
                    return;
                };
                let imp = obj.imp();

                if *imp.generation.borrow() != generation {
                    // Outdated result, discard
                    return;
                }

                imp.text_area.set_working(false);
                match result {
                    Ok(Ok(outcome)) => imp.text_area.set_text(outcome),
                    Ok(Err(message)) => {
                        imp.text_area.set_error(true);
                        imp.text_area.set_error_label(message);
                    }
                    Err(_) => {
                        imp.text_area.set_error(true);
                        imp.text_area
                            .set_error_label(gettext("Formatting failed unexpectedly"));
                    }
                }
            });
        }
    }

    impl ObjectImpl for FormatterView {}
    impl WidgetImpl for FormatterView {}
    impl BinImpl for FormatterView {}
}

glib::wrapper! {
    pub struct FormatterView(ObjectSubclass<imp::FormatterView>)
        @extends gtk::Widget, adw::Bin,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl FormatterView {
    pub fn new(formatter: Box<dyn Formatter>) -> Self {
        let obj: Self = glib::Object::builder().build();
        obj.imp().formatter.replace(Some(Arc::from(formatter)));
        obj.imp().configure();
        obj
    }
}
