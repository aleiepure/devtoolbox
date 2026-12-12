/*
 * formatter_view.rs
 *
 * Copyright (C) 2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

use adw::subclass::prelude::*;
use gettextrs::{gettext, pgettext};
use gtk::prelude::*;
use gtk::{gio, glib, CompositeTemplate};

use std::cell::RefCell;
use std::sync::Arc;

use crate::core::options::ToolOptions;
use crate::core::save_toast::show_saved_toast;
use crate::core::widgets::TextArea;
use crate::formatters::Formatter;

fn extension_for_language(language: &str) -> &str {
    match language {
        "typescript" => "ts",
        other => other,
    }
}

mod imp {

    use std::rc::Rc;

    use crate::core::widgets::OptionsGroup;

    use super::*;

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

        // Dynamically created option rows
        options: RefCell<Option<OptionsGroup>>,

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

            let obj = self.obj().downgrade();
            let on_change: Rc<dyn Fn()> = Rc::new(move || {
                if let Some(obj) = obj.upgrade() {
                    obj.imp().format_text();
                }
            });

            let options = OptionsGroup::new(self.options_group.get(), options, on_change);
            self.options_group.set_visible(!options.is_empty());
            options.update_visibility();

            self.options.replace(Some(options));
            self.update_option_dependent_state();
        }

        /// Read the current value of every option row
        fn collect_options(&self) -> ToolOptions {
            self.options
                .borrow()
                .as_ref()
                .map(OptionsGroup::collect)
                .unwrap_or_default()
        }

        // Show or hide rows whose `visible_when` condition is not satisfied
        fn update_rows_visibility(&self) {
            if let Some(options) = self.options.borrow().as_ref() {
                options.update_visibility();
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
                let extension = language.map(extension_for_language).unwrap_or("txt");

                self.text_area.set_default_save_filename(
                    pgettext("file name", "formatted.{ext}").replace("{ext}", extension),
                );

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

        // Text area emitted a saved signal
        #[template_callback]
        fn on_signal_saved_text_area(&self, saved_path: String) {
            let window = self.obj().root().and_downcast::<gtk::Window>();
            show_saved_toast(&self.toast_overlay, window, &saved_path);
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
