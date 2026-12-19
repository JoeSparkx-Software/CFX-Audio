#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

if [[ $# -ne 1 ]]; then
    echo "Usage: $0 <staging-directory>" >&2
    exit 1
fi

STAGE="$(realpath -e -- "$1")"
APP_ID="io.github.JoeSparkx_Software.CFXAudio"

if [[ "$STAGE" == "/" ]] ||
   [[ ! -f "$STAGE/usr/libexec/cfx-audio/cafx_audio_runner" ]]; then
    echo "Invalid native package staging directory" >&2
    exit 1
fi

# Graphical application
install -Dm755 \
    "$ROOT/target/release/cfx-audio" \
    "$STAGE/usr/bin/cfx-audio"

# Desktop application launcher
install -Dm644 \
    "$ROOT/packaging/desktop/$APP_ID.desktop" \
    "$STAGE/usr/share/applications/$APP_ID.desktop"

# Application icon
install -Dm644 \
    "$ROOT/assets/icons/cfx-audio.svg" \
    "$STAGE/usr/share/icons/hicolor/scalable/apps/$APP_ID.svg"

# Application-specific symbolic icon theme
ICON_THEME="CFXAudio"
ICON_SOURCE="$ROOT/assets/icons/$ICON_THEME"
ICON_DEST="$STAGE/usr/share/icons/$ICON_THEME"

install -Dm644 \
    "$ICON_SOURCE/index.theme" \
    "$ICON_DEST/index.theme"

for icon in "$ICON_SOURCE"/scalable/actions/*.svg
do
    install -Dm644 \
        "$icon" \
        "$ICON_DEST/scalable/actions/$(basename "$icon")"
done

# Native COSMIC applet
APPLET_ID="$APP_ID.Applet"

install -Dm755 \
    "$ROOT/target/release/cfx-applet-cosmic" \
    "$STAGE/usr/bin/cfx-applet-cosmic"

install -Dm644 \
    "$ROOT/packaging/desktop/$APPLET_ID.desktop" \
    "$STAGE/usr/share/applications/$APPLET_ID.desktop"

install -Dm644 \
    "$ROOT/assets/icons/cfx-audio-symbolic.svg" \
    "$STAGE/usr/share/icons/hicolor/scalable/apps/cfx-audio-symbolic.svg"

# Installed systemd user service
UNIT="$STAGE/usr/lib/systemd/user/cfx-audio.service"

install -d "$(dirname "$UNIT")"

sed 's|ExecStart=%h/.local/libexec/cfx-audio/cafx_audio_runner|ExecStart=/usr/libexec/cfx-audio/cafx_audio_runner|' \
    "$ROOT/packaging/systemd/cfx-audio.service" \
    > "$UNIT"

chmod 644 "$UNIT"

grep -Fxq \
    'ExecStart=/usr/libexec/cfx-audio/cafx_audio_runner' \
    "$UNIT"

# Documentation and licence
for file in README.md LICENSE \
    docs/ACKNOWLEDGEMENTS.md \
    docs/COMMAND_LINE_OPTIONS.md
do
    install -Dm644 \
        "$ROOT/$file" \
        "$STAGE/usr/share/doc/cfx-audio/$(basename "$file")"
done

echo "Desktop staging completed: $STAGE"
