#!/usr/bin/env sh

# lint-blueprint.sh
#
# Script to lint blueprint files. See CONTRIBUTING.md
# for details.
#
# Copyright (C) 2026 Alessandro Iepure
# SPDX-License-Identifier: GPL-3.0-or-later

set -eu

cd "$(dirname "$0")/.."

exec blueprint-compiler lint --platform adw \
    src/core src/tools src/encoders src/formatters src/validators "$@"