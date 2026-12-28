#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
set -euo pipefail
umask 022

fail() { echo "Error: $*" >&2; exit 1; }

if [[ $# -ne 4 || ( $1 != --check && $1 != --publish ) ]]; then
    echo "Usage: $0 {--check|--publish} <release-tag> <signed-release-dir> <apt-repo>" >&2
    exit 2
fi

MODE="$1"
TAG="$2"
SIGNED="$(realpath -e -- "$3")"
APT="$(realpath -e -- "$4")"
SOURCE="JoeSparkx-Software/CFX-Audio"
FPR="696831E29CEB5954E4B8F6149B48062B6BD91772"
export GNUPGHOME="$HOME/.local/share/cafx-signing/gnupg"
if [[ -t 0 ]]; then export GPG_TTY="$(tty)"; fi

# Stable is AMD64 only until ARM64 physical hardware validation is complete.
# Keep preview and stable packages in separate pools and indexes.
if [[ "$TAG" =~ ^v([0-9]+\.[0-9]+\.[0-9]+)$ ]]; then
    VERSION="${BASH_REMATCH[1]}"
    CHANNEL=stable
    PRERELEASE=false
    ARCHES=(amd64)
    POOL=pool/stable
    LABEL="CFX Audio Stable"
elif [[ "$TAG" =~ ^v([0-9]+\.[0-9]+\.[0-9]+)-(alpha|beta|rc)\.([1-9][0-9]*)(\.[1-9][0-9]*)?$ ]]; then
    VERSION="${BASH_REMATCH[1]}~${BASH_REMATCH[2]}${BASH_REMATCH[3]}${BASH_REMATCH[4]:-}"
    CHANNEL=preview
    PRERELEASE=true
    ARCHES=(amd64 arm64)
    POOL=pool
    LABEL="CFX Audio Preview"
else
    fail "Expected a version tag, e.g. v1.0.0 or v1.1.0-beta.1"
fi

for tool in git gh gpg gpgv apt-ftparchive dpkg-deb dpkg sha256sum gzip; do
    command -v "$tool" >/dev/null || fail "Missing tool: $tool"
done

[[ "$(git -C "$APT" rev-parse --show-toplevel)" == "$APT" ]] ||
    fail "APT path must be the repository root"
case "$(git -C "$APT" remote get-url origin)" in
    https://github.com/JoeSparkx-Software/CFX-Audio-APT.git|https://github.com/JoeSparkx-Software/CFX-Audio-APT|git@github.com:JoeSparkx-Software/CFX-Audio-APT.git|git@github.com:JoeSparkx-Software/CFX-Audio-APT) ;;
    *) fail "Unexpected APT origin" ;;
esac
[[ "$(git -C "$APT" branch --show-current)" == main ]] || fail "Switch APT repository to main"
[[ -z "$(git -C "$APT" status --porcelain)" ]] || fail "APT repository must be clean"
git -C "$APT" fetch origin main
HEAD_BEFORE="$(git -C "$APT" rev-parse HEAD)"
[[ "$HEAD_BEFORE" == "$(git -C "$APT" rev-parse origin/main)" ]] ||
    fail "APT main must match origin/main (pull first)"

KEY="$APT/cfx-audio.gpg"
[[ -s "$KEY" ]] || fail "Missing repository public key"
ACTUAL="$(gpg --batch --show-keys --with-colons "$KEY" |
    awk -F: '$1=="pub"{p=1;next} $1=="fpr"&&p{print $10;p=0}')"
[[ "$ACTUAL" == "$FPR" ]] || fail "Unexpected repository key fingerprint"

WORK="$(mktemp -d)"
trap 'rm -rf -- "$WORK"' EXIT
mkdir -p "$WORK/released" "$WORK/stage"

# Require an already-published release matching the selected channel.
[[ "$(gh release view "$TAG" --repo "$SOURCE" --json isDraft,isPrerelease --jq ".isDraft == false and .isPrerelease == $PRERELEASE")" == true ]] ||
    fail "Release must be published with the correct prerelease status for $CHANNEL"
gh release download "$TAG" --repo "$SOURCE" --dir "$WORK/released" \
    --pattern SHA256SUMS --pattern SHA256SUMS.asc
cmp "$SIGNED/SHA256SUMS" "$WORK/released/SHA256SUMS"
cmp "$SIGNED/SHA256SUMS.asc" "$WORK/released/SHA256SUMS.asc"
gpgv --keyring "$KEY" "$WORK/released/SHA256SUMS.asc" "$WORK/released/SHA256SUMS"
(
    cd "$SIGNED"
    sha256sum -c SHA256SUMS
)

# Work outside the live checkout until the complete archive has been verified.
STAGE="$WORK/stage"
cp -a "$APT/pool" "$STAGE/"
shopt -s nullglob
for arch in "${ARCHES[@]}"; do
    mkdir -p "$STAGE/$POOL/$arch" "$STAGE/dists/$CHANNEL/main/binary-$arch"
    packages=("$SIGNED"/*_"$arch".deb)
    [[ ${#packages[@]} -eq 1 ]] || fail "Expected exactly one $arch package"
    package="${packages[0]}"
    name="$(basename "$package")"
    [[ "$(dpkg-deb -f "$package" Package)" == cfx-audio ]] || fail "Unexpected package name"
    [[ "$(dpkg-deb -f "$package" Architecture)" == "$arch" ]] || fail "Wrong architecture"
    [[ "$(dpkg-deb -f "$package" Version)" == "$VERSION" ]] || fail "Wrong version"
    (
        cd "$SIGNED"
        grep -Fxq -- "$(sha256sum -- "$name")" SHA256SUMS
    ) || fail "$name is not listed in the signed manifest"

    # Reject downgrades and replacement of immutable package versions.
    for old in "$STAGE/$POOL/$arch/"*.deb; do
        [[ "$(dpkg-deb -f "$old" Package)" == cfx-audio &&
           "$(dpkg-deb -f "$old" Architecture)" == "$arch" ]] ||
            fail "Unexpected package in existing pool: $old"
        old_version="$(dpkg-deb -f "$old" Version)"
        dpkg --compare-versions "$VERSION" ge "$old_version" || fail "Refusing downgrade"
        if [[ "$old_version" == "$VERSION" ]]; then
            cmp -s "$old" "$package" || fail "Version already exists with different contents"
        fi
    done

    target="$STAGE/$POOL/$arch/cfx-audio_${VERSION}_${arch}.deb"
    if [[ -e "$target" ]]; then
        cmp -s "$target" "$package" || fail "Refusing to overwrite package"
    else
        cp -- "$package" "$target"
    fi
    (
        cd "$STAGE"
        index="dists/$CHANNEL/main/binary-$arch/Packages"
        apt-ftparchive packages "$POOL/$arch" > "$index"
        gzip -n -9 -c "$index" > "$index.gz"
        grep -Fxq "Version: $VERSION" "$index" || fail "Version missing from index"
    )
done

(
    cd "$STAGE"
    apt-ftparchive \
        -o APT::FTPArchive::Release::Origin="JoeSparkx Software" \
        -o APT::FTPArchive::Release::Label="$LABEL" \
        -o APT::FTPArchive::Release::Suite="$CHANNEL" \
        -o APT::FTPArchive::Release::Codename="$CHANNEL" \
        -o APT::FTPArchive::Release::Architectures="${ARCHES[*]}" \
        -o APT::FTPArchive::Release::Components=main \
        -o APT::FTPArchive::Release::Description="CFX Audio $CHANNEL releases" \
        release dists/$CHANNEL > "$WORK/Release"
    mv "$WORK/Release" dists/$CHANNEL/Release
    gpg --local-user "$FPR!" --clearsign --output dists/$CHANNEL/InRelease dists/$CHANNEL/Release
    gpg --local-user "$FPR!" --armor --detach-sign --output dists/$CHANNEL/Release.gpg dists/$CHANNEL/Release
    gpgv --keyring "$KEY" dists/$CHANNEL/InRelease
    gpgv --keyring "$KEY" dists/$CHANNEL/Release.gpg dists/$CHANNEL/Release
)
echo "Verified $TAG ($CHANNEL; ${ARCHES[*]})."

if [[ "$MODE" == --check ]]; then
    echo "Check complete; APT checkout and live repository unchanged."
    exit 0
fi

# Never overwrite a concurrent local or remote update.
[[ "$(git -C "$APT" rev-parse HEAD)" == "$HEAD_BEFORE" &&
   "$(git -C "$APT" branch --show-current)" == main &&
   -z "$(git -C "$APT" status --porcelain)" ]] || fail "APT checkout changed during staging"
git -C "$APT" fetch origin main
[[ "$(git -C "$APT" rev-parse origin/main)" == "$HEAD_BEFORE" ]] || fail "Remote APT main changed"

for arch in "${ARCHES[@]}"; do
    mkdir -p "$APT/$POOL/$arch"
    cp -a "$STAGE/$POOL/$arch/." "$APT/$POOL/$arch/"
    git -C "$APT" add -- "$POOL/$arch"
done
mkdir -p "$APT/dists/$CHANNEL"
cp -a "$STAGE/dists/$CHANNEL/." "$APT/dists/$CHANNEL/"
git -C "$APT" add -- "dists/$CHANNEL"
if ! git -C "$APT" diff --cached --quiet; then
    git -C "$APT" commit -m "release: publish CFX Audio $TAG to APT $CHANNEL"
fi
git -C "$APT" push origin main
echo "Pushed APT metadata. Wait for GitHub Pages deployment, then smoke-test APT."
