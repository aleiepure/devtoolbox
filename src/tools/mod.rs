/*
 * mod.rs
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

pub mod base64;
pub mod cert_parse;
pub mod color_blindness;
pub mod color_spaces;
pub mod config_format;
pub mod contrast_check;
pub mod cron_gen;
pub mod cron_parser;
pub mod css_formatter;
pub mod hash;
pub mod html_enc;
pub mod js_formatter;
pub mod json_formatter;
pub mod json_validator;
pub mod linux_permissions;
pub mod lipsum;
pub mod macros;
pub mod markup_formatter;
pub mod number_bases;
pub mod qrcode;
pub mod random;
pub mod regex;
pub mod sql_formatter;
pub mod text_diff;
pub mod text_inspector;
pub mod timestamp;
pub mod url_enc;
pub mod uuid;
pub mod xml_validator;

use once_cell::sync::Lazy;

use crate::tools::macros::ToolCategory;

#[derive(Debug, Clone)]
pub struct ToolMetadata {
    pub id: &'static str,
    pub title: String,
    pub description: String,
    pub sidebar_title: Option<String>,
    pub icon_name: &'static str,
    pub category: &'static ToolCategory,
    pub keywords: &'static [String],
    pub create: fn() -> gtk::Widget,
}

pub static ALL_TOOLS: Lazy<Vec<&'static ToolMetadata>> = Lazy::new(|| {
    let mut tools = vec![
        &*config_format::CONFIG_FORMAT_TOOL_METADATA,
        &*timestamp::TIMESTAMP_TOOL_METADATA,
        &*number_bases::NUMBER_BASES_TOOL_METADATA,
        &*cron_parser::CRON_PARSER_TOOL_METADATA,
        &*cron_gen::CRON_GEN_TOOL_METADATA,
        &*linux_permissions::LINUX_PERMISSIONS_TOOL_METADATA,
        &*html_enc::HTML_ENC_TOOL_METADATA,
        &*base64::BASE64_TOOL_METADATA,
        &*url_enc::URL_ENC_TOOL_METADATA,
        &*lipsum::LIPSUM_TOOL_METADATA,
        &*uuid::UUID_TOOL_METADATA,
        &*random::RANDOM_TOOL_METADATA,
        &*text_inspector::TEXT_INSPECTOR_TOOL_METADATA,
        &*contrast_check::CONTRAST_CHECK_TOOL_METADATA,
        &*color_spaces::COLOR_SPACES_TOOL_METADATA,
        &*regex::REGEX_TOOL_METADATA,
        &*qrcode::QRCODE_TOOL_METADATA,
        &*color_blindness::COLOR_BLINDNESS_TOOL_METADATA,
        &*text_diff::TEXT_DIFF_TOOL_METADATA,
        &*cert_parse::CERT_PARSE_TOOL_METADATA,
        &*hash::HASH_TOOL_METADATA,
        &*json_formatter::JSON_FORMATTER_TOOL_METADATA,
        &*sql_formatter::SQL_FORMATTER_TOOL_METADATA,
        &*markup_formatter::MARKUP_FORMATTER_TOOL_METADATA,
        &*js_formatter::JS_FORMATTER_TOOL_METADATA,
        &*css_formatter::CSS_FORMATTER_TOOL_METADATA,
        &*json_validator::JSON_VALIDATOR_TOOL_METADATA,
        &*xml_validator::XML_VALIDATOR_TOOL_METADATA,
    ];
    tools.sort_by(|a, b| a.category.cmp(&b.category));
    tools
});

pub fn all_tools() -> impl Iterator<Item = &'static ToolMetadata> {
    ALL_TOOLS.iter().copied()
}

/// Returns tools matching the given search terms. Capped at 8 results.
/// Used by the GNOME search provider
pub fn search_tools(terms: &[&str]) -> Vec<&'static ToolMetadata> {
    if terms.is_empty() {
        return Vec::new();
    }

    let lower_terms: Vec<String> = terms.iter().map(|t| t.to_lowercase()).collect();

    ALL_TOOLS
        .iter()
        .copied()
        .filter(|tool| {
            lower_terms.iter().all(|term| {
                tool.title.to_lowercase().contains(term)
                    || tool.description.to_lowercase().contains(term)
                    || tool.id.contains(term)
                    || tool
                        .sidebar_title
                        .as_ref()
                        .map_or(false, |title| title.to_lowercase().contains(term))
                    || tool
                        .keywords
                        .iter()
                        .any(|kw| kw.to_lowercase().contains(term))
            })
        })
        .take(8)
        .collect()
}
