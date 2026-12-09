/*
 * mod.rs
 *
 * Copyright (C) 2025-2026 Alessandro Iepure
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

mod validator;
mod validator_view;

pub use validator::SchemaValidator;
pub use validator::ValidationOutcome;
pub use validator::ValidationReport;
pub use validator_view::ValidatorView;
