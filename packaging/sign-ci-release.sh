#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Called only by the protected release-signing job.
set -euo pipefail
umask 077
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PRIMARY="696831E29CEB5954E4B8F6149B48062B6BD91772"
KEY="$ROOT/packaging/keys/RPM-GPG-KEY-CFXAudio.asc"
fail() { echo "Error: $*" >&2; exit 1; }

[[ ${GITHUB_EVENT_NAME:-} == workflow_dispatch &&
   ${GITHUB_REF:-} == refs/heads/release/* ]] || fail "Manual release branch required"
[[ $# -eq 5 ]] || fail "Five artifact directories required"
[[ "${GITHUB_REF#refs/heads/release/}" == "$(python3 "$ROOT/packaging/package-version.py" semver)" ]] ||
    fail "Release branch and workspace version differ"
: "${CFX_SIGNING_SUBKEY:?Missing signing key}"
: "${CFX_SIGNING_PASSPHRASE:?Missing signing passphrase}"
: "${CFX_SIGNING_FINGERPRINT:?Missing signing fingerprint}"
[[ "$CFX_SIGNING_FINGERPRINT" =~ ^[A-F0-9]{40}$ &&
   "$CFX_SIGNING_FINGERPRINT" != "$PRIMARY" ]] || fail "Expected a signing subkey fingerprint"
[[ "$CFX_SIGNING_PASSPHRASE" != *$'\n'* ]] || fail "Passphrase must be one line"

export GNUPGHOME="$(mktemp -d)"
cleanup() {
    gpgconf --kill gpg-agent >/dev/null 2>&1 || true
    rm -rf -- "$GNUPGHOME"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

# Write protected inputs without logging them or passing them in process arguments.
printf '%s\n' "$CFX_SIGNING_SUBKEY" > "$GNUPGHOME/secret.asc"
printf '%s\n' "$CFX_SIGNING_PASSPHRASE" > "$GNUPGHOME/passphrase"
unset CFX_SIGNING_SUBKEY CFX_SIGNING_PASSPHRASE

# GnuPG's loopback options also apply when rpmsign invokes GnuPG.
printf 'batch\nno-tty\npinentry-mode loopback\npassphrase-file %s\n' \
    "$GNUPGHOME/passphrase" > "$GNUPGHOME/gpg.conf"

# Verify against the checked-in public certificate, not against an arbitrary
# public key supplied alongside the CI secret.
gpg --dearmor --output "$GNUPGHOME/public.gpg" "$KEY"
gpg --with-colons --show-keys "$KEY" |
    awk -F: -v p="$PRIMARY" -v s="$CFX_SIGNING_FINGERPRINT" '
        $1=="pub" { primary++; kind="pub" }
        $1=="sub" { kind="sub" }
        $1=="fpr" && kind=="pub" { if ($10==p) p_ok=1; kind="" }
        $1=="fpr" && kind=="sub" { if ($10==s) s_ok=1; kind="" }
        END { exit !(primary==1 && p_ok && s_ok) }
    ' || fail "Public certificate fingerprint mismatch"

gpg --import "$GNUPGHOME/secret.asc"
rm -f "$GNUPGHOME/secret.asc"
gpg --with-colons --with-subkey-fingerprint --list-secret-keys |
    awk -F: -v p="$PRIMARY" -v s="$CFX_SIGNING_FINGERPRINT" '
        $1=="sec" { primary++; if ($15!="#") bad=1; kind="sec" }
        $1=="ssb" { subkeys++; if ($15!="+") bad=1; kind="ssb" }
        $1=="fpr" && kind=="sec" { if ($10==p) p_ok=1; kind="" }
        $1=="fpr" && kind=="ssb" { if ($10==s) s_ok=1; kind="" }
        END { exit !(primary==1 && subkeys==1 && !bad && p_ok && s_ok) }
    ' || fail "Expected only the approved secret subkey and an unavailable primary"

printf '%s\n' "CFX Audio CI signing preflight" > "$GNUPGHOME/probe"
gpg --local-user "$CFX_SIGNING_FINGERPRINT!" --detach-sign "$GNUPGHOME/probe"
gpgv --keyring "$GNUPGHOME/public.gpg" --status-fd 1 "$GNUPGHOME/probe.sig" "$GNUPGHOME/probe" |
    awk -v f="$CFX_SIGNING_FINGERPRINT" -v p="$PRIMARY" '
        $1=="[GNUPG:]" && $2=="VALIDSIG" && $3==f && $NF==p { valid=1 }
        END { exit !valid }
    ' || fail "Signing preflight failed"

export CFX_CI_SIGNING=1
bash "$ROOT/packaging/sign-release.sh" "$@"
