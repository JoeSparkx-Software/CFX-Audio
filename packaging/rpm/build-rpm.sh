#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later

set -euo pipefail
umask 022

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"

if [[ $# -ne 3 ]]; then
    echo "Usage: $0 <staging-directory> <version> <release>" >&2
    exit 1
fi

STAGE="$(realpath -e -- "$1")"
VERSION="$2"
RELEASE="$3"

for binary in \
    usr/bin/cosmic-audio-fx \
    usr/bin/cosmic-audio-fx-cli \
    usr/libexec/cosmic-audio-fx/cafx_audio_runner
do
    if [[ ! -x "$STAGE/$binary" ]]; then
        echo "Missing binary: $binary" >&2
        exit 1
    fi
done

WORK="$(mktemp -d /tmp/cafx-rpm.XXXXXX)"
trap 'rm -rf -- "$WORK"' EXIT

mkdir -p "$WORK"/{BUILD,BUILDROOT,RPMS,SOURCES,SPECS,SRPMS}

rpmbuild -bb \
    --define "_topdir $WORK" \
    --define "cafx_stage $STAGE" \
    --define "cafx_version $VERSION" \
    --define "cafx_release $RELEASE" \
    "$ROOT/packaging/rpm/cosmic-audio-fx.spec"

mkdir -p "$ROOT/dist"

find "$WORK/RPMS" \
    -type f -name '*.rpm' \
    -exec cp -v -t "$ROOT/dist" {} +

echo "RPM packaging completed"
