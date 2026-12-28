# CFX Audio packaging

## Distribution targets

| Format | Architecture | Status |
| --- | --- | --- |
| DEB | x86_64 | Official |
| RPM | x86_64 | Official |
| Arch package | x86_64 | Experimental; desktop validation ongoing |
| AppImage | x86_64 | Experimental |
| DEB | arm64 (AArch64) | Experimental native CI build |

Flatpak and Snap are not currently maintainer-led development targets.

Initial ARM64 CI compilation and automated tests succeeded. Physical ARM64 hardware, DSP, audio routing and desktop validation remain outstanding; do not describe the architecture as production-supported.

## Common staging

The native build installs the audio engine, CLI and factory
presets into a staging directory.

The desktop staging script adds the graphical application,
COSMIC applet, desktop registration, icons, documentation
and systemd user service.

Package-specific scripts consume this common layout.

## Native packages

Native DEB, RPM and Arch packages provide system integration,
including the installed background engine service.

Native package staging includes the COSMIC applet, the Control Centre launcher and metallic application icon, and the monochrome applet icon.

Installing the package does not automatically register the applet on a panel. In a COSMIC/Wayland session, choose **CFX Audio - Cosmic / Wayland** in Control Centre Settings → Applets, select a panel and start the applet. The native COSMIC panel settings remain an alternative. The existing application and applet IDs are unchanged.

## Signed APT repository (stable and preview)

The public [CFX Audio APT repository](https://github.com/JoeSparkx-Software/CFX-Audio-APT) is hosted via GitHub Pages. It serves stable AMD64 DEB packages and retains the preview channel for AMD64 prereleases and experimental ARM64 packages. User installation instructions are in the [README](../README.md#install-from-the-apt-repository) and the [APT installation page](https://joesparkx-software.github.io/CFX-Audio-APT/).

Metadata is generated and signed locally; the private key stays in the maintainer's existing GnuPG keyring. The release assets in GitHub Releases remain the authoritative approved artifacts. Do not publish unsigned CI builds or replace an existing package with different bytes at the same version.

### Publishing a release

Prerequisites: Bash, Git, authenticated GitHub CLI, GnuPG, apt-utils, dpkg and gzip; a clean, up-to-date local clone of the APT repository on main, and the complete locally signed release directory (including all files in SHA256SUMS). Both Debian architectures must be available for preview; stable publishes AMD64 only.

After the approved release is published on GitHub, run the publishing script from the CFX Audio checkout. For stable 1.0.0, use:

```bash
bash packaging/publish-apt.sh --check v1.0.0 /path/to/signed-release ~/Documents/GitHub/CFX-Audio-APT
```

The check mode verifies the published release manifests, checksums, package name/version/architecture, repository key and staged signatures. It requires the local signing key but does not modify or publish the APT checkout. Use the actual release tag and signed directory each time.

Once checks pass, publish using the same arguments with the explicit publish option:

```bash
bash packaging/publish-apt.sh --publish v1.0.0 /path/to/signed-release ~/Documents/GitHub/CFX-Audio-APT
```

Use check mode rather than republishing an existing release. The script selects stable or preview using the release tag, requires matching GitHub prerelease status, generates indexes for that channel, retains existing packages, signs Release and InRelease, commits only the selected pool and channel metadata, and pushes main. Stable packages live under pool/stable; preview retains its existing architecture pools. It rejects downgrades, altered existing package versions and a dirty or out-of-date checkout. If a publish fails after committing locally, inspect Git status and the remote before retrying; do not force-push.

Wait for the APT repository's GitHub Pages deployment and validate the live signatures, package candidate, download and installation. Check repository disk usage as versions accumulate; historical packages are retained for now. Periodic metadata refresh, expiry policy and repository retention are deferred until needed.

### Release checklist

- [ ] Build all release formats from the exact release commit and verify CI outputs.
- [ ] Run the protected CI signing workflow on the exact release branch; verify the signed artifacts.
- [ ] Verify signed checksums, package metadata and release tag; publish the approved GitHub release with the appropriate prerelease flag.
- [ ] Run publish-apt.sh in check mode and review successful verification.
- [ ] Run publish-apt.sh in publish mode and wait for GitHub Pages deployment.
- [ ] Verify live InRelease with the pinned public key and run apt update; confirm apt-cache policy cfx-audio points to the new version.
- [ ] Test package download, clean installation or upgrade as appropriate; check engine, presets and applet.
- [ ] Confirm website, release notes and documentation links; archive signed assets locally.

Alpha 5 established the repository and passed live AMD64 signature, download and reinstallation tests. The maintainer subsequently reported a successful live AMD64 APT upgrade to Alpha 5.1. Fresh APT installs and ARM64 audio testing remain outstanding. The publishing script passed its check-only test against the published Alpha 5 release using the actual maintainer signing key. Both freshly generated metadata signatures verified; the live APT repository was unchanged. The first live publication using the script succeeded for Alpha 5.1; both architecture indexes include the new release and retain Alpha 5. Alpha 5.2 was published after the APT public certificate was refreshed to include the CI signing subkey, and the maintainer confirmed the AMD64 upgrade.

## Arch Linux

The Arch CI job builds in an Arch Linux container and produces
an x86_64 package using makepkg.

The package can be installed with pacman -U after downloading
and verifying the relevant artifact.

Arch packaging and desktop compatibility remain under validation.
The current CI PKGBUILD is not an official AUR submission.

## Experimental ARM64 Debian package

`.github/workflows/arm64.yml` runs on a native ARM64 Ubuntu runner and builds/tests the C++ engine and Rust workspace, stages the GUI and applet, checks AArch64 ELF architecture and produces an `arm64.deb` artifact. This is not an x86_64 cross-compilation target.

Trigger the job for the branch or release commit under test:

```bash
gh workflow run arm64.yml --ref feature/applet-management
```

Replace the example branch with the exact release branch or tag when preparing a release.

The artifact is named `cfx-audio-debian-arm64-experimental`. No ARM64 RPM, Arch or AppImage is currently built by this workflow. Verify the package was built from the intended release commit before signing or publishing it.

Native CI does not verify real audio hardware, real-time DSP performance or desktop behaviour. Community testers with physical ARM64 machines are invited to report results using the [testing guide](TESTING.md).

## Experimental AppImage

The experimental AppImage includes the GUI, CLI, audio engine,
factory presets and bundled application resources.

It uses the host Linux audio environment and is not a sandbox.

Execution modes:

    ./CFX-Audio.AppImage
    ./CFX-Audio.AppImage --cli --status
    ./CFX-Audio.AppImage --engine

Use the actual downloaded filename.

The portable engine can be started as a transient systemd user
service. Existing native CFX services may be reused when present.

Current limitations:

- Automatic startup at login is not supported.
- Native COSMIC applet registration is not included.
- Clean-system audio and lifecycle testing is required.
- Moving or deleting the AppImage while its service is running
  may prevent subsequent engine startup.
- Compatibility with older Linux distributions is not guaranteed.

## Continuous integration

GitHub Actions builds and tests the native engine and Rust workspace.

Packaging jobs produce:

- cfx-audio-debian-amd64
- cfx-audio-rpm-x86_64
- cfx-audio-arch-x86_64
- cfx-audio-appimage-x86_64

The separate ARM64 workflow produces `cfx-audio-debian-arm64-experimental`. For complete development packaging on feature branches, manually dispatch `ci.yml`; the x86_64 staging archive is an intermediate build artifact, not an installable package.

The experimental AppImage and Arch jobs may be non-blocking during
development. A green overall CI result does not necessarily mean
every experimental artifact was produced.

Inspect the individual packaging jobs and downloadable artifacts.

## Release integrity

Development artifacts provide SHA256 checksums. Check the downloaded package against its matching artifact checksum file before installing it. Checksums alone do not authenticate an artifact.

Official release signing is manual-dispatch only on a `release/*` branch.
Ordinary pushes and pull requests do not receive signing secrets.

For a release branch whose suffix matches the workspace version, run:

    gh workflow run ci.yml --ref release/0.1.0-alpha.5.2

This dispatch builds and tests x86_64 and experimental ARM64 in the
same workflow run. Approve the `release-signing` environment only
after checking the release commit and all packaging jobs. The signing
job requires both Debian architectures, RPM, Arch and AppImage and
uploads `cfx-audio-signed-release` after successful verification.
The artifact is not automatically published. Download it and inspect
its contents before attaching the assets to the GitHub release.

The environment is restricted to release branches and requires maintainer
approval. Configure the encrypted secrets `CFX_SIGNING_SUBKEY` (export
of the signing-only secret subkey, never the primary private key) and
`CFX_SIGNING_PASSPHRASE`, and the environment variable
`CFX_SIGNING_FINGERPRINT` with the full signing subkey fingerprint.
The corresponding public certificate is checked into
`packaging/keys/RPM-GPG-KEY-CFXAudio.asc`. Rotate or revoke the CI
subkey if necessary and update the public certificate and environment.
Keep the primary secret offline from CI. The CI job deletes its
temporary keyring when finished.

Local signing remains available through `packaging/sign-release.sh`;
it explicitly selects the primary key. Debian and AppImage artifacts
are authenticated by the signed SHA256 manifest, RPM and Arch also
have package signatures. APT metadata continues to be signed locally
with the primary key. Update the APT repository public certificate
before publishing the first subkey-signed release; existing APT
installations retain trust in the unchanged primary key.
Users verifying release checksums or RPM/Arch signatures should refresh
their copy of the public certificate to include the signing subkey.

The Alpha 5.2 automated release workflow completed successfully. GitHub
normalised the tilde in the uploaded Debian asset filenames to a dot.
For this release, restore the exact filenames in the signed manifest
before running checksum verification or the APT publisher:

```bash
mv -n 'cfx-audio_0.1.0.alpha5.2_amd64.deb' 'cfx-audio_0.1.0~alpha5.2_amd64.deb'
mv -n 'cfx-audio_0.1.0.alpha5.2_arm64.deb' 'cfx-audio_0.1.0~alpha5.2_arm64.deb'
sha256sum -c SHA256SUMS
```

Run these commands in the directory containing the downloaded release
assets, renaming only the files present. Never edit signed checksums.
Alpha 6 will normalise release asset names before manifest generation;
Debian package metadata and APT pool filenames will retain canonical versions.
