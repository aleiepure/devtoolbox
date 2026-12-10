/*
 * encoder_view.rs
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::prelude::*;
use gtk::{gdk, gio, glib, CompositeTemplate};

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use crate::core::options::ToolOptions;
use crate::core::widgets::{OptionsGroup, TextArea};
use crate::encoders::{Encoder, EncoderDirection};

mod imp {
    use super::*;

    #[derive(Default, CompositeTemplate)]
    #[template(resource = "/me/iepure/devtoolbox/encoders/encoder_view.ui")]
    pub struct EncoderView {
        // Template widgets
        #[template_child]
        toast_overlay: TemplateChild<adw::ToastOverlay>,
        #[template_child]
        options_group: TemplateChild<adw::PreferencesGroup>,
        #[template_child]
        direction_toggle_group: TemplateChild<adw::ToggleGroup>,
        #[template_child]
        input_area: TemplateChild<TextArea>,
        #[template_child]
        output_area: TemplateChild<TextArea>,

        // Encoder
        pub encoder: RefCell<Option<Arc<dyn Encoder>>>,

        // Dynamically created option rows
        options: RefCell<Option<OptionsGroup>>,

        // Generation counter used to discard outdated encoding results
        generation: RefCell<u64>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for EncoderView {
        const NAME: &'static str = "EncoderView";
        type Type = super::EncoderView;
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
    impl EncoderView {
        /// Configure the view from the given encoder.
        /// Called once in `EncoderView::new()`.
        pub fn configure(&self) {
            let options = {
                let encoder = self.encoder.borrow();
                let encoder = encoder
                    .as_ref()
                    .expect("Encoder must be set on EncoderView");

                // Predefined direction option
                let encode_toggle = adw::Toggle::builder().label(encoder.encode_label()).build();
                let decode_toggle = adw::Toggle::builder().label(encoder.decode_label()).build();
                self.direction_toggle_group.add(encode_toggle);
                self.direction_toggle_group.add(decode_toggle);
                self.direction_toggle_group.set_active(0);

                self.configure_area(
                    &self.input_area,
                    encoder.input_title(),
                    encoder.input_extensions(),
                    encoder.input_syntax_language(),
                    encoder.show_line_numbers(),
                );
                self.configure_area(
                    &self.output_area,
                    encoder.output_title(),
                    None,
                    encoder.output_syntax_language(),
                    encoder.show_line_numbers(),
                );

                encoder.options()
            };

            let obj = self.obj().downgrade();
            let on_change: Rc<dyn Fn()> = Rc::new(move || {
                if let Some(obj) = obj.upgrade() {
                    obj.imp().encode_text();
                }
            });

            let options = OptionsGroup::new(self.options_group.get(), options, on_change);
            options.update_visibility();

            self.options.replace(Some(options));
        }

        /// Apply encoder-provided presentation to a text area.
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

        /// Read the current value of every option row
        fn collect_options(&self) -> ToolOptions {
            self.options
                .borrow()
                .as_ref()
                .map(OptionsGroup::collect)
                .unwrap_or_default()
        }

        fn current_direction(&self) -> EncoderDirection {
            if self.direction_toggle_group.active() == 0 {
                EncoderDirection::Encode
            } else {
                EncoderDirection::Decode
            }
        }

        fn reset_error(&self) {
            self.input_area.set_error(false);
            self.output_area.set_error(false);
        }

        // Direction changed
        #[template_callback]
        fn on_signal_notify_active_direction_toggle_group(&self) {
            self.encode_text();
        }

        // Input text changed
        #[template_callback]
        fn on_signal_changed_input_area(&self) {
            self.encode_text();
        }

        // Input text area was cleared by the user
        #[template_callback]
        fn on_signal_cleared_input_area(&self) {
            *self.generation.borrow_mut() += 1;
            self.output_area.clear();
            self.reset_error();
            self.toast_overlay.dismiss_all();
        }

        // Input text area emitted an error
        #[template_callback]
        fn on_signal_error_input_area(&self, error_message: String) {
            let toast = adw::Toast::builder().title(error_message).build();
            self.toast_overlay.add_toast(toast);
        }

        // Output text area emitted an error
        #[template_callback]
        fn on_signal_error_output_area(&self, error_message: String) {
            let toast = adw::Toast::builder().title(error_message).build();
            self.toast_overlay.add_toast(toast);
        }

        fn encode_text(&self) {
            let Some(encoder) = self.encoder.borrow().clone() else {
                return;
            };

            // An option changed or direction was switched
            if let Some(options) = self.options.borrow().as_ref() {
                options.update_visibility();
            }

            let text = self.input_area.text();
            let direction = self.current_direction();
            let options = self.collect_options();

            let generation = {
                let mut gen = self.generation.borrow_mut();
                *gen += 1;
                *gen
            };

            // Previous errors no longer apply
            self.reset_error();

            // Nothing to convert if input is empty
            if text.is_empty() {
                self.output_area.clear();
                return;
            }

            let obj = self.obj().downgrade();
            glib::spawn_future_local(async move {
                let result =
                    gio::spawn_blocking(move || encoder.convert(&text, direction, &options)).await;

                let Some(obj) = obj.upgrade() else {
                    return;
                };
                let imp = obj.imp();

                if *imp.generation.borrow() != generation {
                    // Outdated result, discard
                    return;
                }

                match result {
                    Ok(Ok(outcome)) => {
                        imp.output_area.set_text(outcome);
                        imp.reset_error();
                    }
                    Ok(Err(message)) => {
                        imp.output_area.clear();
                        imp.output_area.set_error(true);
                        imp.output_area.set_error_label(message);
                    }
                    Err(_) => {
                        imp.output_area.clear();
                        imp.output_area.set_error(true);
                        imp.output_area
                            .set_error_label(gettext("Conversion failed unexpectedly"));
                    }
                }
            });
        }
    }

    impl ObjectImpl for EncoderView {
        fn constructed(&self) {
            self.parent_constructed();

            // Highlight the input while file is dragged over it
            let drop_target =
                gtk::DropTarget::new(gdk::FileList::static_type(), gdk::DragAction::COPY);

            let area = self.input_area.clone();
            drop_target.connect_enter(move |_, _, _| {
                area.set_dragging(true);
                gdk::DragAction::COPY
            });

            let area = self.input_area.clone();
            drop_target.connect_leave(move |_| {
                area.set_dragging(false);
            });

            self.obj().add_controller(drop_target);
        }
    }

    impl WidgetImpl for EncoderView {}
    impl BinImpl for EncoderView {}
}

glib::wrapper! {
    pub struct EncoderView(ObjectSubclass<imp::EncoderView>)
        @extends gtk::Widget, adw::Bin,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl EncoderView {
    pub fn new(encoder: Box<dyn Encoder>) -> Self {
        let obj: Self = glib::Object::builder().build();
        obj.imp().encoder.replace(Some(Arc::from(encoder)));
        obj.imp().configure();
        obj
    }
}
