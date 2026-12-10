#! /bin/bash

# new-tool.sh
#
# Script to create a new tool directory with boilerplate files. See CONTRIBUTING.md
# for details.
#
# Copyright (C) 2025-2026 Alessandro Iepure
# SPDX-License-Identifier: GPL-3.0-or-later

set -e

FORMATTER=false
VALIDATOR=false
ENCODER=false
TOOL_ID=""

usage() {
    echo "Usage: ./new-tool.sh [--formatter | --validator | --encoder] <tool-id>"
    echo ""
    echo "Options:"
    echo "  --formatter    Scaffold a formatter tool (uses the shared FormatterView)"
    echo "  --validator    Scaffold a validator tool (uses the shared ValidatorView)"
    echo "  --encoder      Scaffold an encoder tool (uses the shared EncoderView)"
    echo "  -h, --help     Show this help message"
    echo ""
    echo "Examples:"
    echo "  ./new-tool.sh my_new_tool"
    echo "  ./new-tool.sh --formatter xml_formatter"
    echo "  ./new-tool.sh --validator xml_validator"
    echo "  ./new-tool.sh --encoder base64_encoder"
}

# Parse arguments
while [ $# -gt 0 ]; do
    case "$1" in
        --formatter)
            FORMATTER=true
            shift
            ;;
        --validator)
            VALIDATOR=true
            shift
            ;;
        --encoder)
            ENCODER=true
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        -*)
            echo "Unknown option: $1"
            usage
            exit 1
            ;;
        *)
            TOOL_ID="$1"
            shift
            ;;
    esac
done

MODE_COUNT=0
[ "$FORMATTER" = true ] && MODE_COUNT=$((MODE_COUNT + 1))
[ "$VALIDATOR" = true ] && MODE_COUNT=$((MODE_COUNT + 1))
[ "$ENCODER" = true ] && MODE_COUNT=$((MODE_COUNT + 1))
if [ $MODE_COUNT -gt 1 ]; then
    echo "Error: Exactly one of --formatter, --validator, and --encoder are mutually exclusive. Use only one."
    usage
    exit 1
fi

if [ -z "$TOOL_ID" ]; then
    usage
    exit 1
fi

TOOL_ID_UPPER=$(echo "$TOOL_ID" | tr '[:lower:]' '[:upper:]')
TOOL_ID_PASCAL=$(echo "$TOOL_ID" | sed -r 's/(^|_)([a-z])/\U\2/g')
TOOL_ID_WIDGET="${TOOL_ID_PASCAL}Widget"

TOOL_DIR="src/tools/$TOOL_ID"

# Check if tool already exists
if [ -d "$TOOL_DIR" ]; then
    echo "Error: Tool '$TOOL_ID' already exists at $TOOL_DIR"
    exit 1
fi

SHARED_VIEW=false
if [ "$FORMATTER" = true ] || [ "$VALIDATOR" = true ] || [ "$ENCODER" = true ]; then
    SHARED_VIEW=true
fi

if [ "$FORMATTER" = true ]; then
    echo "Creating formatter tool: $TOOL_ID"
elif [ "$VALIDATOR" = true ]; then
    echo "Creating validator tool: $TOOL_ID"
elif [ "$ENCODER" = true ]; then
    echo "Creating encoder tool: $TOOL_ID"
else
    echo "Creating tool: $TOOL_ID"
fi
echo ""

# MARK: Create tool directory
mkdir -p "$TOOL_DIR"

# MARK: Create mod.rs
if [ "$FORMATTER" = true ]; then
cat > "$TOOL_DIR/mod.rs" << EOF
/*
 * mod.rs
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
*/

use crate::define_tool;
use crate::formatters::FormatterView;
use crate::tools::macros::ToolCategory;
use gtk::prelude::*;

mod $TOOL_ID;
use $TOOL_ID::$TOOL_ID_PASCAL;
use gettextrs::pgettext;

define_tool!(
    create: || FormatterView::new(Box::new($TOOL_ID_PASCAL)).upcast(),
    id: "$TOOL_ID",
    title: pgettext("Tool Title", ""),  // TODO: add title
    description: pgettext("Tool Description", ""), // TODO: add description
    sidebar_title: None, // Some(pgettext("Tool Sidebar Title", "")),
    category: &ToolCategory::Formatters,
    keywords: ["".to_string()], // TODO: add keywords
);
EOF
elif [ "$VALIDATOR" = true ]; then
cat > "$TOOL_DIR/mod.rs" << EOF
/*
 * mod.rs
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
*/

use crate::define_tool;
use crate::tools::macros::ToolCategory;
use crate::validators::ValidatorView;
use gtk::prelude::*;

mod $TOOL_ID;
use $TOOL_ID::$TOOL_ID_PASCAL;
use gettextrs::pgettext;

define_tool!(
    create: || ValidatorView::new(Box::new($TOOL_ID_PASCAL)).upcast(),
    id: "$TOOL_ID",
    title: pgettext("Tool Title", ""),  // TODO: add title
    description: pgettext("Tool Description", ""), // TODO: add description
    sidebar_title: None, // Some(pgettext("Tool Sidebar Title", "")),
    category: &ToolCategory::Validators,
    keywords: ["".to_string()], // TODO: add keywords
);
EOF
elif [ "$ENCODER" = true ]; then
cat > "$TOOL_DIR/mod.rs" << EOF
/*
 * mod.rs
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

use crate::define_tool;
use crate::encoders::EncoderView;
use crate::tools::macros::ToolCategory;
use gtk::prelude::*;

mod $TOOL_ID;
use $TOOL_ID::$TOOL_ID_PASCAL;
use gettextrs::pgettext;

define_tool!(
    create: || EncoderView::new(Box::new($TOOL_ID_PASCAL)).upcast(),
    id: "$TOOL_ID",
    title: pgettext("Tool Title", ""),  // TODO: add title
    description: pgettext("Tool Description", ""), // TODO: add description
    sidebar_title: None, // Some(pgettext("Tool Sidebar Title", "")),
    category: &ToolCategory::Encoders,
    keywords: ["".to_string()], // TODO: add keywords
);
EOF
else
cat > "$TOOL_DIR/mod.rs" << EOF
/*
 * mod.rs
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
*/

use crate::define_tool;
use crate::tools::macros::ToolCategory;
use gtk::prelude::*;

mod $TOOL_ID;
pub use $TOOL_ID::$TOOL_ID_WIDGET;
use gettextrs::pgettext;

define_tool!(
    create: || $TOOL_ID_WIDGET::new().upcast(),
    id: "$TOOL_ID",
    title: pgettext("Tool Title", ""),  // TODO: add title
    description: pgettext("Tool Description", ""), // TODO: add description
    sidebar_title: None, // Some(pgettext("Tool Sidebar Title", "")),
    category: &ToolCategory::Converters, // TODO: Change as needed
    keywords: ["".to_string()], // TODO: add keywords
);
EOF
fi
echo "$TOOL_DIR/mod.rs: file created."

# MARK: Create rust file
if [ "$FORMATTER" = true ]; then
cat > "$TOOL_DIR/$TOOL_ID.rs" << EOF
/*
 * $TOOL_ID.rs
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
*/

use gettextrs::{gettext, pgettext};

use crate::formatters::{Formatter, FormatterOption, FormatterOptions};

pub struct $TOOL_ID_PASCAL;

impl Formatter for $TOOL_ID_PASCAL {
    fn format(&self, text: &str, options: &FormatterOptions) -> Result<String, String> {
        // TODO: implement the formatting logic
        Err(gettext("Not implemented"))
    }

    fn options(&self) -> Vec<FormatterOption> {
        // TODO: remove if the formatter has no options
        vec![FormatterOption::indents(4)]
    }

    fn syntax_language(&self) -> Option<&'static str> {
        // TODO: set the sourceview language id, or None to disable highlighting
        None
    }

    fn show_line_numbers(&self) -> bool {
        // TODO: set line numbers visibility
        true
    }

    fn open_dialog_filter_extensions(&self) -> Option<&'static str> {
        // TODO: comma-separated list of extensions, or None to show all files
        None
    }

    fn action_button_label(&self) -> String {
        pgettext("verb/action", "Format").to_string()
    }

    fn text_area_title(&self) -> String {
        gettext("").to_string() // TODO: add text area title
    }
}
EOF
elif [ "$VALIDATOR" = true ]; then
cat > "$TOOL_DIR/$TOOL_ID.rs" << EOF
/*
 * $TOOL_ID.rs
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
*/

use gettextrs::gettext;

use crate::validators::{SchemaValidator, ValidationReport};

pub struct $TOOL_ID_PASCAL;

impl SchemaValidator for $TOOL_ID_PASCAL {
    fn validate(&self, _document: &str, _schema: &str) -> ValidationReport {
        // TODO: implement the validation logic
        ValidationReport::hidden()
    }

    fn document_label(&self) -> String {
        gettext("").to_string() // TODO: add document text area title
    }

    fn schema_label(&self) -> String {
        gettext("").to_string() // TODO: add schema text area title
    }

    fn document_syntax_language(&self) -> Option<&'static str> {
        // TODO: set the sourceview language id, or None to disable highlighting
        None
    }

    fn schema_syntax_language(&self) -> Option<&'static str> {
        // TODO: set the sourceview language id, or None to disable highlighting
        None
    }

    fn document_show_line_numbers(&self) -> bool {
        true // TODO: set to false to hide line numbers
    }

    fn schema_show_line_numbers(&self) -> bool {
        true // TODO: set to false to hide line numbers
    }

    fn document_extensions(&self) -> Option<&'static str> {
        // TODO: comma-separated list of extensions, or None to show all files
        None
    }

    fn schema_extensions(&self) -> Option<&'static str> {
        // TODO: comma-separated list of extensions, or None to show all files
        None
    }
}
EOF
elif [ "$ENCODER" = true ]; then
cat > "$TOOL_DIR/$TOOL_ID.rs" << EOF
/*
 * $TOOL_ID.rs
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
*/

use gettextrs::gettext;

use crate::core::options::ToolOptions;
use crate::encoders::{Encoder, EncoderDirection};

pub struct $TOOL_ID_PASCAL;

impl Encoder for $TOOL_ID_PASCAL {
    fn convert(
        &self,
        text: &str,
        direction: EncoderDirection,
        options: &ToolOptions,
    ) -> Result<String, String> {
        match direction {
            EncoderDirection::Encode => {
                // TODO: implement the encoding logic
                Err(gettext("Not implemented"))
            }
            EncoderDirection::Decode => {
                // TODO: implement the decoding logic
                Err(gettext("Not implemented"))
            }
        }
    }

    // TODO: remove if the encoder has no extra options
    // fn options(&self) -> Vec<ToolOption> {
    //     vec![ToolOption::switch(
    //         "example",
    //         "chain-link",
    //         gettext("Example"),
    //         gettext("Example option"),
    //         false,
    //     )]
    // }

    fn input_syntax_language(&self) -> Option<&'static str> {
        // TODO: set the sourceview language id, or None to disable highlighting
        None
    }

    fn show_line_numbers(&self) -> bool {
        // TODO: set line numbers visibility
        false
    }

    fn input_extensions(&self) -> Option<&'static str> {
        // TODO: comma-separated list of extensions, or None to show all files
        None
    }
}
EOF
else
cat > "$TOOL_DIR/$TOOL_ID.rs" << EOF
/*
 * $TOOL_ID.rs
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
*/

use adw::subclass::prelude::*;
use gtk::prelude::*;
use gtk::{glib, glib::Properties, CompositeTemplate};

use std::cell::RefCell;

mod imp {
    use super::*;

    #[derive(Debug, Default, CompositeTemplate, Properties)]
    #[template(resource = "/me/iepure/devtoolbox/tools/$TOOL_ID/$TOOL_ID.ui")]
    #[properties(wrapper_type = super::$TOOL_ID_WIDGET)]
    pub struct $TOOL_ID_WIDGET {
        // Template widgets
        #[template_child]
        toast_overlay: TemplateChild<adw::ToastOverlay>,

        // Properties (if not needed, remove Properties derive and this section)
        // #[property(get, set, type = bool, default = false)]
        // example_property: RefCell<bool>,

        // Other fields
        // example_variable: RefCell<bool>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for $TOOL_ID_WIDGET {
        const NAME: &'static str = "$TOOL_ID_WIDGET";
        type Type = super::$TOOL_ID_WIDGET;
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
    impl $TOOL_ID_WIDGET {
        // Template callbacks and closures
        // #[template_callback]
        // fn on_signal_signalname_widgetid(&self) {}

        // Other methods
    }

    #[glib::derived_properties] // Remove this line if no properties
    impl ObjectImpl for $TOOL_ID_WIDGET {
        fn constructed(&self) {
            self.parent_constructed();
            // Initialization code here, delete whole function if not needed
        }

        // Delete this whole block if not defining custom signals
        fn signals() -> &'static [glib::subclass::Signal] {
            static SIGNALS: &[glib::subclass::Signal] = &[
                // Define signals here
                // glib::subclass::Signal::builder("signal-name")
                //     .param_types(&[])
                //     .build(),
            ];
            SIGNALS
        }
    }

    impl WidgetImpl for $TOOL_ID_WIDGET {}
    impl BinImpl for $TOOL_ID_WIDGET {}
}

glib::wrapper! {
    pub struct $TOOL_ID_WIDGET(ObjectSubclass<imp::$TOOL_ID_WIDGET>)
        @extends gtk::Widget, adw::Bin,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl $TOOL_ID_WIDGET {
    pub fn new() -> Self {
        glib::Object::builder().build()
    }
}
EOF
fi
echo "$TOOL_DIR/$TOOL_ID.rs: file created."

# MARK: Create blueprint file (regular tools only; formatters, validators and 
# encoders reuse the shared view)
if [ "$SHARED_VIEW" = false ]; then
cat > "$TOOL_DIR/$TOOL_ID.blp" << EOF
/*
 * $TOOL_ID.blp
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
*/
using Gtk 4.0;
using Adw 1;

template \$$TOOL_ID_WIDGET : Adw.Bin {
  Adw.ToastOverlay toast_overlay {
    child: ScrolledWindow {
      child: Adw.Clamp {
        vexpand: true;
        maximum-size: 1200;
        tightening-threshold: 600;

        child: Box {
          orientation: vertical;
          spacing: 12;
          margin-bottom: 12;
          margin-top: 12;

          // MARK: - Tool Settings
          Adw.PreferencesGroup {
            title: _("Options");
            // Define Rows based on tool functionality, remove preferences group
            // if not needed.
          }

          // MARK: - Tool Main Content
          Box {
            Label {
              label: "Replace this box/label with the tool main content.";
            }
          }
        };
      };
    };
  }
}
EOF
echo "$TOOL_DIR/$TOOL_ID.blp: file created."
fi

# MARK: Update src/tools/mod.rs
TOOLS_MOD="src/tools/mod.rs"

# Add module declaration
if ! grep -q "^pub mod $TOOL_ID;" "$TOOLS_MOD"; then
    LAST_MOD_LINE=$(grep -n "^pub mod " "$TOOLS_MOD" | tail -1 | cut -d: -f1)
    sed -i "${LAST_MOD_LINE}a pub mod $TOOL_ID;" "$TOOLS_MOD"
fi

# Add to ALL_TOOLS array
if ! grep -q "${TOOL_ID}::${TOOL_ID_UPPER}_TOOL_METADATA" "$TOOLS_MOD"; then
    # Insert before the closing `];` of the `vec!` inside ALL_TOOLS
    sed -i "/pub static ALL_TOOLS/,/^    ];$/ {
        /^    ];$/i\        \&*${TOOL_ID}::${TOOL_ID_UPPER}_TOOL_METADATA,
    }" "$TOOLS_MOD"
fi
echo "$TOOLS_MOD: file updated."

# MARK: Update gresource.xml
GRESOURCE="src/devtoolbox.gresource.xml"

# Add icon entry (all tools)
if ! grep -q "alias=\"${TOOL_ID}-symbolic.svg\"" "$GRESOURCE"; then
    sed -i "/<!-- Tool icons -->/,/<\/gresource>/ {
        /<\/gresource>/i\    <file compressed=\"true\" alias=\"${TOOL_ID}-symbolic.svg\">..\/data\/icons\/symbolic\/tools\/${TOOL_ID}-symbolic.svg<\/file>
    }" "$GRESOURCE"
fi

# Add UI entry (regular tools only; formatters, validators, and encoders reuse a
# shared view)
if [ "$SHARED_VIEW" = false ]; then
    if ! grep -q "tools/${TOOL_ID}/${TOOL_ID}.ui" "$GRESOURCE"; then
        sed -i "/<!-- Tools -->/,/^  <\/gresource>/ {
            /^  <\/gresource>/i\    <file>tools\/${TOOL_ID}\/${TOOL_ID}.ui<\/file>
        }" "$GRESOURCE"
    fi
fi
echo "$GRESOURCE: file updated."

# MARK: Update src/meson.build (regular tools only; formatters, validators, and
# encoders have no per-tool .blp)
if [ "$SHARED_VIEW" = false ]; then
MESON_BUILD="src/meson.build"

if ! grep -q "'tools/${TOOL_ID}/${TOOL_ID}.blp'" "$MESON_BUILD"; then
    LAST_BLUEPRINT_LINE=$(grep -n "\.blp'," "$MESON_BUILD" | tail -1 | cut -d: -f1)
    sed -i "${LAST_BLUEPRINT_LINE}a\  'tools/${TOOL_ID}/${TOOL_ID}.blp'," "$MESON_BUILD"
fi
echo "$MESON_BUILD: file updated."
fi

# MARK: Update gschema.xml
GSETTINGS="data/me.iepure.devtoolbox.gschema.xml"

if ! grep -q "<choice value=\"${TOOL_ID}\" />" "$GSETTINGS"; then
    sed -i "/<key name=\"last-tool\"/,/<\/choices>/ {
        /<\/choices>/i\                <choice value=\"${TOOL_ID}\" />
    }" "$GSETTINGS"
fi
echo "$GSETTINGS: file updated."

echo ""
if [ "$FORMATTER" = true ]; then
    echo "Boilerplate creation for formatter '$TOOL_ID' completed."
    echo "Manual steps:"
    echo "1. Add icon: data/icons/symbolic/tools/${TOOL_ID}-symbolic.svg"
    echo "2. Fill in metadata in src/tools/${TOOL_ID}/mod.rs"
    echo "3. Implement the formatting logic in src/tools/${TOOL_ID}/${TOOL_ID}.rs"
elif [ "$VALIDATOR" = true ]; then
    echo "Boilerplate creation for validator '$TOOL_ID' completed."
    echo "Manual steps:"
    echo "1. Add icon: data/icons/symbolic/tools/${TOOL_ID}-symbolic.svg"
    echo "2. Fill in metadata in src/tools/${TOOL_ID}/mod.rs"
    echo "3. Implement the validation logic in src/tools/${TOOL_ID}/${TOOL_ID}.rs"
elif [ "$ENCODER" = true ]; then
    echo "Boilerplate creation for encoder '$TOOL_ID' completed."
    echo "Manual steps:"
    echo "1. Add icon: data/icons/symbolic/tools/${TOOL_ID}-symbolic.svg"
    echo "2. Fill in metadata in src/tools/${TOOL_ID}/mod.rs"
    echo "3. Implement the conversion logic in src/tools/${TOOL_ID}/${TOOL_ID}.rs"
else
    echo "Boilerplate creation for tool '$TOOL_ID' completed."
    echo "Manual steps:"
    echo "1. Add icon: data/icons/symbolic/tools/${TOOL_ID}-symbolic.svg"
    echo "2. Fill in metadata in src/tools/${TOOL_ID}/mod.rs"
    echo "3. Implement tool UI in src/tools/${TOOL_ID}/${TOOL_ID}.blp"
    echo "4. Implement tool logic in src/tools/${TOOL_ID}/${TOOL_ID}.rs"
fi
