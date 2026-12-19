#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later

set -euo pipefail

umask 022

if [[ $# -ne 2 ]]; then
    echo "Usage: $0 <staging-directory> <version>" >&2
    exit 1
fi

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
STAGE="$(realpath -e -- "$1")"
VERSION="$2"
PACKAGE="cfx-audio"
ARCH="$(dpkg --print-architecture)"

: "${DEB_MAINTAINER:?Set DEB_MAINTAINER to a name and email address}"

dpkg --validate-version "$VERSION"

for binary in \
    usr/bin/cfx-audio \
    usr/bin/cfx-applet-cosmic \
    usr/bin/cfx-audio-cli \
    usr/libexec/cfx-audio/cafx_audio_runner
do
    if [[ ! -x "$STAGE/$binary" ]]; then
        echo "Missing binary: $binary" >&2
        exit 1
    fi
done

WORK="$(mktemp -d /tmp/cafx-deb.XXXXXX)"
trap 'rm -rf -- "$WORK"' EXIT

PKG="$WORK/debian/$PACKAGE"

mkdir -p "$PKG" "$WORK/debian"
cp -a "$STAGE/." "$PKG/"

# Minimal metadata for shared-library dependency scanning.
cat > "$WORK/debian/control" <<CONTROL
Source: $PACKAGE
Section: sound
Priority: optional
Maintainer: $DEB_MAINTAINER

Package: $PACKAGE
Architecture: any
Description: System-wide audio enhancement for Linux
CONTROL

SHLIBS="$(
    cd "$WORK"

    dpkg-shlibdeps -O \
        -e"$PKG/usr/bin/cfx-audio" \
        -e"$PKG/usr/bin/cfx-applet-cosmic" \
        -e"$PKG/usr/bin/cfx-audio-cli" \
        -e"$PKG/usr/libexec/cfx-audio/cafx_audio_runner" |
        sed -n 's/^shlibs:Depends=//p'
)"

if [[ -z "$SHLIBS" ]]; then
    echo "Could not determine shared-library dependencies" >&2
    exit 1
fi

SIZE="$(du -sk "$PKG" | cut -f1)"

mkdir -p "$PKG/DEBIAN"

# Normalise package directory permissions.
find "$PKG" -type d -exec chmod 0755 {} +


cat > "$PKG/DEBIAN/control" <<CONTROL
Package: $PACKAGE
Version: $VERSION
Section: sound
Priority: optional
Architecture: $ARCH
Maintainer: $DEB_MAINTAINER
Installed-Size: $SIZE
Conflicts: cosmic-audio-fx
Depends: $SHLIBS, pipewire, wireplumber, systemd, init-system-helpers (>= 1.66), libwayland-client0, libwayland-cursor0, fontconfig
Recommends: pipewire-pulse, libvulkan1, libegl1, libgl1, xdg-desktop-portal
Homepage: https://github.com/JoeSparkx-Software/CFX-Audio
Description: System-wide audio enhancement for Linux
 CFX Audio provides real-time audio enhancement,
 equalisation, audio presets and system-wide PipeWire
 integration through a native graphical application.
 .
 Includes a persistent background audio engine and a
 command-line control interface.
CONTROL

# Package lifecycle scripts
for script in prerm postinst postrm
do
    install -m755         "$ROOT/packaging/debian/$script"         "$PKG/DEBIAN/$script"
done

mkdir -p "$ROOT/dist"

OUTPUT="$ROOT/dist/${PACKAGE}_${VERSION}_${ARCH}.deb"

dpkg-deb --root-owner-group --build "$PKG" "$OUTPUT"

echo
echo "Package created successfully:"
echo "$OUTPUT"
