#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later

set -euo pipefail

CLI="$1"

expect_success() {
    if "$CLI" "$@" >/dev/null 2>&1; then
        echo "[PASS] $*"
    else
        echo "[FAIL] $*"
        exit 1
    fi
}

expect_failure() {
    local result=0

    "$CLI" "$@" >/dev/null 2>&1 || result=$?

    if [[ "$result" -eq 1 ]]; then
        echo "[PASS] Rejected: $*"
    else
        echo "[FAIL] Unexpected exit code $result: $*"
        exit 1
    fi
}

expect_success --help

expect_failure
expect_failure --status
expect_failure --power=2
expect_failure --power=-1
expect_failure --power=true
expect_failure --preset=
expect_failure --set_effect=
expect_failure --set_effect=bass:999
expect_failure --set_effect=bass:-1
expect_failure --set_effect=bass:NaN
expect_failure --set_effect=bass:inf
expect_failure --set_effect=bass:5abc
expect_failure --set_effect=bass
expect_failure --set_effect=bass:5,
expect_failure --set_effect=bass:5,bass:8
expect_failure --invalid-option
expect_failure --power=1 --power=0


# Equalizer argument validation
expect_failure --num_bands=7
expect_failure --num_bands=0
expect_failure --num_bands=32
expect_failure --num_bands=10.5

expect_failure --set_band_gain=
expect_failure --set_band_gain=31:5
expect_failure --set_band_gain=-1:5
expect_failure --set_band_gain=0:13
expect_failure --set_band_gain=0:-13
expect_failure --set_band_gain=0:NaN
expect_failure --set_band_gain=0:2,0:3
expect_failure --set_band_gain=0:2,00:3
expect_failure --set_band_gain=0:2,

expect_failure --set_band_freq=
expect_failure --set_band_freq=0:-20
expect_failure --set_band_freq=0:99999
expect_failure --set_band_freq=0:NaN

expect_failure --balance=21
expect_failure --balance=-21
expect_failure --master_gain=21
expect_failure --master_gain=-21
expect_failure --filter_q=0.5
expect_failure --filter_q=3.5
expect_failure --volume_leveling=-1
expect_failure --volume_leveling=5

echo "All CLI smoke tests passed."
