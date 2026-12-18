#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 ERIS contributors

payload_directory=$(CDPATH= cd -- "$(dirname "$0")" && pwd -P) || exit 1
temporary=/tmp/eris-uninstaller

cp "$payload_directory/eris-uninstaller" "$temporary" || exit 1
chmod 0700 "$temporary" || exit 1

exec "$temporary"