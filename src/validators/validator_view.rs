/*
 * validator_view.rs
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::{gio, glib, CompositeTemplate};

use std::cell::RefCell;
use std::sync::Arc;
use std::time::Duration;

use crate::core::widgets::TextArea;
use crate::validators::{SchemaValidator, ValidationOutcome, ValidationReport};

/// Delay between the last edit and the validation run
const DEBOUNCE_MILLIS: u32 = 300;

mod imp {
    use gtk::prelude::WidgetExt;

    use super::*;

    #[derive(Default, CompositeTemplate)]
    #[template(resource = "/me/iepure/devtoolbox/validators/validator_view.ui")]
    pub struct ValidatorView {
        // Template widgets
        #[template_child]
        toast_overlay: TemplateChild<adw::ToastOverlay>,
        #[template_child]
        document_area: TemplateChild<TextArea>,
        #[template_child]
        schema_area: TemplateChild<TextArea>,
        #[template_child]
        result_revealer: TemplateChild<gtk::Revealer>,
        #[template_child]
        result_icon: TemplateChild<gtk::Image>,
        #[template_child]
        result_title: TemplateChild<gtk::Label>,
        #[template_child]
        result_message: TemplateChild<gtk::Label>,

        // Validator
        pub validator: RefCell<Option<Arc<dyn SchemaValidator>>>,

        // Generation counter used to discard outdated validation results
        generation: RefCell<u64>,

        // Pending debounce timeout, if any
        debounce_source: RefCell<Option<glib::SourceId>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for ValidatorView {
        const NAME: &'static str = "ValidatorView";
        type Type = super::ValidatorView;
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
    impl ValidatorView {
        /// Configure the view from the given validator.
        /// Called once in `ValidatorView::new()`.
        pub fn configure(&self) {
            let validator = {
                let validator = self.validator.borrow();
                validator
                    .as_ref()
                    .expect("Validator must be set on ValidatorView")
                    .clone()
            };

            self.configure_area(
                &self.document_area,
                validator.document_label(),
                validator.document_extensions(),
                validator.document_syntax_language(),
                validator.document_show_line_numbers(),
            );
            self.configure_area(
                &self.schema_area,
                validator.schema_label(),
                validator.schema_extensions(),
                validator.schema_syntax_language(),
                validator.schema_show_line_numbers(),
            );

            self.result_revealer.set_reveal_child(false);
        }

        /// Apply validator-provider presentation to a text area.
        fn configure_area(
            &self,
            area: &TextArea,
            title: String,
            extensions: Option<&'static str>,
            language: Option<&'static str>,
            show_line_numbers: bool,
        ) {
            area.set_title(title);

            match language {
                Some(language) => {
                    area.set_highlight_syntax(true);
                    area.set_language(language);
                }
                None => area.set_highlight_syntax(false),
            }

            area.set_show_line_numbers(show_line_numbers);

            match extensions {
                Some(extensions) => {
                    area.set_filter_custom_files(true);
                    let extensions: glib::StrV = extensions
                        .split(',')
                        .map(|s| glib::GString::from(s.trim()))
                        .collect();
                    area.set_filter_custom_file_extensions(extensions);
                }
                None => area.set_filter_custom_files(false),
            }
        }

        /// Restart debounce timer. Called on every edit
        fn schedule_validation(&self) {
            self.cancel_scheduled_validation();

            let obj = self.obj().downgrade();
            let source = glib::timeout_add_local_once(
                Duration::from_millis(DEBOUNCE_MILLIS.into()),
                move || {
                    if let Some(obj) = obj.upgrade() {
                        obj.imp().debounce_source.replace(None);
                        obj.imp().run_validation();
                    }
                },
            );
            self.debounce_source.replace(Some(source));
        }

        fn cancel_scheduled_validation(&self) {
            if let Some(source) = self.debounce_source.borrow_mut().take() {
                source.remove();
            }
        }

        /// Drop any in-flight or scheduled validation and hide the result box
        fn reset_validation(&self) {
            self.cancel_scheduled_validation();
            *self.generation.borrow_mut() += 1;
            self.result_revealer.set_reveal_child(false);
            self.document_area.set_error(false);
            self.schema_area.set_error(false);
        }

        /// Run the validator on current inputs
        fn run_validation(&self) {
            let Some(validator) = self.validator.borrow().clone() else {
                return;
            };

            let document = self.document_area.text();
            let schema = self.schema_area.text();

            let generation = {
                let mut generation = self.generation.borrow_mut();
                *generation += 1;
                *generation
            };

            // Previous errors no longer apply: both need the be re-validated
            self.document_area.set_error(false);
            self.schema_area.set_error(false);

            // Nothing to validate if either input is empty
            if document.trim().is_empty() || schema.trim().is_empty() {
                self.result_revealer.set_reveal_child(false);
                return;
            }

            let obj = self.obj().downgrade();
            glib::spawn_future_local(async move {
                let report =
                    gio::spawn_blocking(move || validator.validate(&document, &schema)).await;

                let Some(obj) = obj.upgrade() else {
                    return;
                };
                let imp = obj.imp();

                if *imp.generation.borrow() != generation {
                    return; // Outdated result, discard
                }

                match report {
                    Ok(report) => imp.apply_report(report),
                    Err(_) => imp.show_toast(gettext("Validation failed unexpectedly")),
                }
            });
        }

        /// Render a [`ValidationReport`] in the view
        fn apply_report(&self, report: ValidationReport) {
            if let Some(message) = report.document_error {
                self.document_area.set_error(true);
                self.document_area.set_error_label(message);
            }

            if let Some(message) = report.schema_error {
                self.schema_area.set_error(true);
                self.schema_area.set_error_label(message);
            }

            let Some(outcome) = report.outcome else {
                self.result_revealer.set_reveal_child(false);
                return;
            };

            let (icon_name, title, message, css_class) = match outcome {
                ValidationOutcome::Valid(message) => (
                    "check-round-outline2-symbolic",
                    gettext("Valid"),
                    message,
                    "success",
                ),
                ValidationOutcome::Invalid(message) => (
                    "round-exclamation-symbolic",
                    gettext("Invalid"),
                    message,
                    "error",
                ),
            };

            self.result_icon.set_icon_name(Some(icon_name));
            self.result_icon.remove_css_class("success");
            self.result_icon.remove_css_class("error");
            self.result_icon.add_css_class(css_class);
            self.result_title.set_label(&title);
            self.result_title.remove_css_class("success");
            self.result_title.remove_css_class("error");
            self.result_title.add_css_class(css_class);
            self.result_message.set_label(&message);
            self.result_revealer.set_reveal_child(true);
        }

        fn show_toast(&self, message: String) {
            let toast = adw::Toast::builder().title(message).build();
            self.toast_overlay.add_toast(toast);
        }

        // Signal callbacks
        #[template_callback]
        fn on_signal_changed_document_area(&self) {
            self.schedule_validation();
        }

        #[template_callback]
        fn on_signal_changed_schema_area(&self) {
            self.schedule_validation();
        }

        #[template_callback]
        fn on_signal_cleared_document_area(&self) {
            self.reset_validation();
        }

        #[template_callback]
        fn on_signal_cleared_schema_area(&self) {
            self.reset_validation();
        }

        #[template_callback]
        fn on_signal_error_document_area(&self, error_message: String) {
            self.show_toast(error_message);
        }

        #[template_callback]
        fn on_signal_error_schema_area(&self, error_message: String) {
            self.show_toast(error_message);
        }
    }

    impl ObjectImpl for ValidatorView {}
    impl WidgetImpl for ValidatorView {}
    impl BinImpl for ValidatorView {}
}

glib::wrapper! {
    pub struct ValidatorView(ObjectSubclass<imp::ValidatorView>)
        @extends gtk::Widget, adw::Bin,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl ValidatorView {
    pub fn new(validator: Box<dyn SchemaValidator>) -> Self {
        let obj: Self = glib::Object::builder().build();
        obj.imp().validator.replace(Some(Arc::from(validator)));
        obj.imp().configure();
        obj
    }
}
