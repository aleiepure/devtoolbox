/*
 * formatter_view.rs
 *
 * Copyright (C) 2025 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
*/

use adw::subclass::prelude::*;
use gtk::prelude::*;
use gtk::{gio, glib, CompositeTemplate};

use std::cell::RefCell;
use std::sync::Arc;

use crate::core::widgets::TextArea;
use crate::formatters::Formatter;

mod imp {
    use super::*;
    use gettextrs::gettext;

    #[derive(Default, CompositeTemplate)]
    #[template(resource = "/me/iepure/devtoolbox/formatters/formatter_view.ui")]
    pub struct FormatterView {
        // Template widgets
        #[template_child]
        toast_overlay: TemplateChild<adw::ToastOverlay>,
        #[template_child]
        options_group: TemplateChild<adw::PreferencesGroup>,
        #[template_child]
        indents_spinrow: TemplateChild<adw::SpinRow>,
        #[template_child]
        text_area: TemplateChild<TextArea>,

        // Formatter
        pub formatter: RefCell<Option<Arc<dyn Formatter>>>,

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
            let formatter = self.formatter.borrow();
            let formatter = formatter
                .as_ref()
                .expect("Formatter must be set on FormatterView");

            self.options_group
                .set_visible(formatter.show_tool_options());

            self.text_area.set_title(formatter.text_area_title());
            match formatter.syntax_language() {
                Some(lang) => {
                    self.text_area.set_highlight_syntax(true);
                    self.text_area.set_language(lang);
                }
                None => self.text_area.set_highlight_syntax(false),
            }

            self.text_area
                .set_action_button_label(formatter.action_button_label());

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
        }

        // Action button clicked
        #[template_callback]
        fn on_signal_action_clicked_text_area(&self) {
            self.format_text();
        }

        // Indents changed
        #[template_callback]
        fn on_signal_notify_value_indents_spinrow(&self) {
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

            let text = self.text_area.text();
            if text.is_empty() {
                return;
            }

            let indents = self.indents_spinrow.value().round() as u32;
            let generation = {
                let mut gen = self.generation.borrow_mut();
                *gen += 1;
                *gen
            };

            self.text_area.set_working(true);
            self.text_area.set_error(false);

            let obj = self.obj().downgrade();
            glib::spawn_future_local(async move {
                let result = gio::spawn_blocking(move || formatter.format(&text, indents)).await;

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
