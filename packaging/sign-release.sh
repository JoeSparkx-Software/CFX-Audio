#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later

set -euo pipefail
umask 022

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

if [[ $# -lt 4 || $# -gt 5 ]]; then
    echo "Usage: $0 <deb-dir> <rpm-dir> <arch-dir> <appimage-dir> [arm64-deb-dir]"
    exit 1
fi

export GNUPGHOME="$HOME/.local/share/cafx-signing/gnupg"
export GPG_TTY="$(tty)"

FPR="696831E29CEB5954E4B8F6149B48062B6BD91772"
KEY="$ROOT/packaging/keys/RPM-GPG-KEY-CFXAudio.asc"

DEB_DIR="$(realpath -e -- "$1")"
RPM_DIR="$(realpath -e -- "$2")"
ARCH_DIR="$(realpath -e -- "$3")"
APPIMAGE_DIR="$(realpath -e -- "$4")"

shopt -s nullglob

DEBS=("$DEB_DIR"/*_amd64.deb)
RPMS=("$RPM_DIR"/*.rpm)
ARCHS=("$ARCH_DIR"/*.pkg.tar.zst)
APPIMAGES=("$APPIMAGE_DIR"/*.AppImage)

ARM64_DEBS=()

if [[ $# -eq 5 ]]; then
    ARM64_DIR="$(realpath -e -- "$5")"
    ARM64_DEBS=("$ARM64_DIR"/*_arm64.deb)

    if [[ ${#ARM64_DEBS[@]} -ne 1 ]]; then
        echo "Expected exactly one ARM64 Debian package"
        exit 1
    fi
fi


if [[ ${#DEBS[@]} -ne 1 ||
      ${#RPMS[@]} -ne 1 ||
      ${#ARCHS[@]} -ne 1 ||
      ${#APPIMAGES[@]} -ne 1 ]]; then
    echo "Expected exactly one package of each format"
    exit 1
fi

echo "=== VERIFYING ORIGINAL ARTIFACTS ==="

verify_artifact() {
    local dir="$1"
    local file="$2"

    (
        cd "$dir"
        sha256sum "$(basename "$file")" |
            cmp - SHA256SUMS
    )
}

verify_artifact "$DEB_DIR" "${DEBS[0]}"
verify_artifact "$RPM_DIR" "${RPMS[0]}"
verify_artifact "$ARCH_DIR" "${ARCHS[0]}"
verify_artifact "$APPIMAGE_DIR" "${APPIMAGES[0]}"

EXPECTED_VERSION="$(python3 "$ROOT/packaging/package-version.py" deb)"

test "$(dpkg-deb -f "${DEBS[0]}" Architecture)" = "amd64"
test "$(dpkg-deb -f "${DEBS[0]}" Version)" = "$EXPECTED_VERSION"

if [[ ${#ARM64_DEBS[@]} -eq 1 ]]; then
    verify_artifact "$ARM64_DIR" "${ARM64_DEBS[0]}"

    test "$(dpkg-deb -f "${ARM64_DEBS[0]}" Architecture)" = "arm64"
    test "$(dpkg-deb -f "${ARM64_DEBS[0]}" Version)" = "$EXPECTED_VERSION"
fi


mkdir -p "$ROOT/dist"

OUT="$(mktemp -d "$ROOT/dist/signed-release.XXXXXX")"

cp "${DEBS[0]}" \
   "${ARM64_DEBS[@]}" \
   "${RPMS[0]}" \
   "${ARCHS[0]}" \
   "${APPIMAGES[0]}" \
   "$KEY" "$OUT/"

cd "$OUT"

echo "=== SIGNING RPM ==="

rpmsign --addsign \
    --define "_openpgp_sign gpg" \
    --key-id "$FPR" \
    ./*.rpm

echo "=== SIGNING ARCH PACKAGE ==="

gpg --local-user "$FPR" \
    --detach-sign \
    ./*.pkg.tar.zst

echo "=== VERIFYING ARCH PACKAGE SIGNATURE ==="

gpg --verify \
    ./*.pkg.tar.zst.sig \
    ./*.pkg.tar.zst

echo "=== GENERATING RELEASE CHECKSUMS ==="

sha256sum \
    *.deb \
    *.rpm \
    *.pkg.tar.zst \
    *.pkg.tar.zst.sig \
    *.AppImage \
    RPM-GPG-KEY-CFXAudio.asc \
    > SHA256SUMS

echo "=== SIGNING CHECKSUMS ==="

gpg --local-user "$FPR" \
    --armor --detach-sign SHA256SUMS

echo "=== VERIFYING CHECKSUM SIGNATURE ==="

gpg --verify SHA256SUMS.asc SHA256SUMS

sha256sum -c SHA256SUMS

echo
echo "Signed release assets created:"
echo "$OUT"

ls -lh
