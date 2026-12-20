# CFX Audio packaging

## Distribution targets

| Format | Architecture | Status |
| --- | --- | --- |
| DEB | x86_64 | Official |
| RPM | x86_64 | Official |
| Arch package | x86_64 | Experimental; desktop validation ongoing |
| AppImage | x86_64 | Experimental |
| DEB | arm64 (AArch64) | Experimental native CI build |

Flatpak is not currently a maintainer-led development target.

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

Official releases follow the project's signing and release
verification process. CI artifacts are not automatically
approved or signed public releases.
