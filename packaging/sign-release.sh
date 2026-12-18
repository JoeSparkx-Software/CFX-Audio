#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later

set -euo pipefail
umask 022

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

if [[ $# -ne 2 ]]; then
    echo "Usage: $0 <deb-artifact-directory> <rpm-artifact-directory>"
    exit 1
fi

export GNUPGHOME="$HOME/.local/share/cafx-signing/gnupg"
export GPG_TTY="$(tty)"

FPR="696831E29CEB5954E4B8F6149B48062B6BD91772"
KEY="$ROOT/packaging/keys/RPM-GPG-KEY-CosmicAudioFX.asc"

DEB_DIR="$(realpath -e -- "$1")"
RPM_DIR="$(realpath -e -- "$2")"

shopt -s nullglob

DEBS=("$DEB_DIR"/*.deb)
RPMS=("$RPM_DIR"/*.rpm)

if [[ ${#DEBS[@]} -ne 1 || ${#RPMS[@]} -ne 1 ]]; then
    echo "Expected exactly one DEB and one RPM"
    exit 1
fi

echo "=== VERIFYING ORIGINAL ARTIFACTS ==="

(
    cd "$DEB_DIR"
    sha256sum "$(basename "${DEBS[0]}")" |
        cmp - SHA256SUMS
)

(
    cd "$RPM_DIR"
    sha256sum "$(basename "${RPMS[0]}")" |
        cmp - SHA256SUMS
)

mkdir -p "$ROOT/dist"

OUT="$(mktemp -d "$ROOT/dist/signed-release.XXXXXX")"

cp "${DEBS[0]}" "${RPMS[0]}" "$KEY" "$OUT/"

cd "$OUT"

echo "=== SIGNING RPM ==="

rpmsign --addsign \
    --define "_openpgp_sign gpg" \
    --key-id "$FPR" \
    ./*.rpm

echo "=== GENERATING RELEASE CHECKSUMS ==="

sha256sum *.deb *.rpm \
    RPM-GPG-KEY-CosmicAudioFX.asc > SHA256SUMS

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
