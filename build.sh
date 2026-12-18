#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 ERIS contributors

set -eu

cd "$(dirname "$0")"

cargo build --locked --release --target x86_64-unknown-linux-musl -p eris-runtime -p eris-uninstaller
cargo build --locked --release --target x86_64-unknown-linux-musl -p eris-installer

cargo build --locked --release --target-dir target -p eris-builder
