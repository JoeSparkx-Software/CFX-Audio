#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later

import os
import re
import sys
import tomllib
from pathlib import Path

root = Path(__file__).resolve().parents[1]

with (root / "Cargo.toml").open("rb") as file:
    version = tomllib.load(file)["workspace"]["package"]["version"]

match = re.fullmatch(
    r"(\d+\.\d+\.\d+)(?:-(alpha|beta|rc)\.([1-9]\d*)(\.[1-9]\d*)?)?",
    version,
)

if not match:
    raise SystemExit(f"Unsupported package version: {version}")

base, channel, number, hotfix = match.groups()

deb_version = base
rpm_version = base
rpm_release = "1"

if channel:
    prerelease = f"{channel}{number}{hotfix or ''}"
    deb_version = f"{base}~{prerelease}"
    rpm_release = f"0.1.{prerelease}"

ref = os.environ.get("GITHUB_REF", "")
run = os.environ.get("GITHUB_RUN_NUMBER", "")

if run and not ref.startswith("refs/heads/release/"):
    if not run.isdigit():
        raise SystemExit("Invalid CI run number")

    deb_version += f"+ci{run}"
    rpm_release += f".ci{run}"

values = {
    "deb": deb_version,
    "rpm-version": rpm_version,
    "rpm-release": rpm_release,
    "semver": version,
}

if len(sys.argv) != 2 or sys.argv[1] not in values:
    raise SystemExit(
        "Usage: package-version.py "
        "<deb|rpm-version|rpm-release|semver>"
    )

print(values[sys.argv[1]])
