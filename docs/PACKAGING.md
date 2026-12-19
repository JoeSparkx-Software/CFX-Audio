# CFX Audio packaging

## Distribution targets

| Format | Architecture | Status |
| --- | --- | --- |
| DEB | x86_64 | Official |
| RPM | x86_64 | Official |
| Arch package | x86_64 | In development |
| AppImage | x86_64 | Experimental |

Flatpak is not currently a maintainer-led development target.

ARM64 and other processor architectures require independent
development and hardware validation.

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

The COSMIC applet is included in Alpha 4 native package staging.

It does not automatically become active simply because the
package is installed.

## Arch Linux

The Arch CI job builds in an Arch Linux container and produces
an x86_64 package using makepkg.

The package can be installed with pacman -U after downloading
and verifying the relevant artifact.

Arch packaging and desktop compatibility remain under validation.
The current CI PKGBUILD is not an official AUR submission.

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

The experimental AppImage and Arch jobs may be non-blocking during
development. A green overall CI result does not necessarily mean
every experimental artifact was produced.

Inspect the individual packaging jobs and downloadable artifacts.

## Release integrity

Development artifacts provide SHA256 checksums.

Official releases follow the project's signing and release
verification process. CI artifacts are not automatically
approved or signed public releases.
