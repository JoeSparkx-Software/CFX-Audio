#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later

set -euo pipefail

if [[ $# -ne 3 ]]; then
    echo "Usage: $0 <stage-directory> <version> <linuxdeploy>" >&2
    exit 1
fi

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
STAGE="$(realpath -e -- "$1")"
VERSION="$2"
LINUXDEPLOY="$(realpath -e -- "$3")"

APP_ID="io.github.JoeSparkx_Software.CFXAudio"

WORK="$(mktemp -d)"
trap 'rm -rf -- "$WORK"' EXIT

APPDIR="$WORK/AppDir"

mkdir -p "$APPDIR"
cp -a "$STAGE/." "$APPDIR/"

mv "$APPDIR/usr/libexec/cfx-audio/cafx_audio_runner" \
   "$APPDIR/usr/bin/cafx_audio_runner"

# Native package integration is not installed in portable mode.
rm -f "$APPDIR/usr/lib/systemd/user/cfx-audio.service"
rm -f "$APPDIR/usr/share/applications/$APP_ID.Applet.desktop"
rm -f "$APPDIR/usr/bin/cfx-applet-cosmic"

mkdir -p "$ROOT/dist"

cd "$WORK"

export ARCH=x86_64
export APPIMAGE_EXTRACT_AND_RUN=1
export VERSION

"$LINUXDEPLOY" \
    --appdir "$APPDIR" \
    --executable "$APPDIR/usr/bin/cfx-audio" \
    --executable "$APPDIR/usr/bin/cfx-audio-cli" \
    --executable "$APPDIR/usr/bin/cafx_audio_runner" \
    --desktop-file "$STAGE/usr/share/applications/$APP_ID.desktop" \
    --icon-file "$STAGE/usr/share/icons/hicolor/scalable/apps/$APP_ID.svg" \
    --custom-apprun "$ROOT/packaging/appimage/AppRun" \
    --output appimage

shopt -s nullglob
images=("$WORK"/*.AppImage)

if [[ ${#images[@]} -ne 1 ]]; then
    echo "Expected exactly one generated AppImage" >&2
    exit 1
fi

OUTPUT="$ROOT/dist/CFX-Audio-${VERSION}-x86_64.AppImage"

mv "${images[0]}" "$OUTPUT"
chmod 755 "$OUTPUT"

echo "AppImage created: $OUTPUT"
