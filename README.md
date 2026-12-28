<p align="center">
  <img src="assets/icons/cfx-audio.svg" width="128" alt="CFX Audio logo">
</p>

<h1 align="center">CFX Audio</h1>

<p align="center">
  Native, system-wide audio enhancement for Linux<br>
  Developed by JoeSparkx Software
</p>

<p align="center">
  <a href="https://joesparkx-software.github.io/cfx-audio/">Website</a> ·
  <a href="https://github.com/JoeSparkx-Software/CFX-Audio/releases">Download</a> ·
  <a href="https://github.com/JoeSparkx-Software/CFX-Audio/wiki/">Documentation Wiki</a> ·
  <a href="https://github.com/JoeSparkx-Software/CFX-Audio/discussions">Community</a>
</p>

---

CFX Audio is free, open-source audio enhancement for Linux, designed to improve and customise the sound of music, games, films and everyday audio. It combines the established FxSound DSP foundation with native PipeWire integration and a Rust/libcosmic interface.

![CFX Audio Control Centre](https://joesparkx-software.github.io/cfx-audio/assets/cfxtheme.png)

## Features

- System-wide audio processing, clarity, ambience, surround, dynamic boost and bass enhancement.
- Adjustable 5, 10, 15, 20 and 31-band equalizer, spectrum visualizer and custom sound presets.
- Device selection, Bluetooth detection, system volume and mute controls.
- Persistent background engine with optional startup at login.
- Ten selectable colour themes and metallic SVG branding.
- Native COSMIC panel applet and Control Centre applet management.
- Wayland-first graphics compatibility with automatic software OpenGL on X11.

Closing CFX Audio Control Centre does not stop audio enhancement.

### Native COSMIC applet

<img src="https://joesparkx-software.github.io/cfx-audio/assets/applet2.png" width="450" alt="CFX Audio native COSMIC panel applet">

The bundled applet controls enhancement, volume, mute, physical output and presets without opening the Control Centre.

#### Adding the COSMIC applet

On COSMIC/Wayland, install a native package, open **Settings → Applets**, select **CFX Audio - Cosmic / Wayland**, choose a panel or dock and select **Start applet**. Alternatively, add it using COSMIC's panel settings. Other desktops may receive community-maintained integrations.

[Full COSMIC applet guide](https://github.com/JoeSparkx-Software/CFX-Audio/wiki/COSMIC-Applet) · [Colour themes and Control Centre](https://github.com/JoeSparkx-Software/CFX-Audio/wiki/Control-Centre)

## Installation

### Install from the APT repository

The signed APT repository is recommended for compatible Debian-based Linux distributions. The **stable** channel is for AMD64; the **preview** channel remains available for experimental ARM64 and prerelease testing. Packages require glibc 2.39 or newer, PipeWire, systemd and compatible dependencies.

For first-time setup, install curl and GnuPG if needed, then run this block in Bash. It verifies the expected public key fingerprint before registering the repository.

```bash
(
    set -euo pipefail

    BASE="https://joesparkx-software.github.io/CFX-Audio-APT"
    FPR="696831E29CEB5954E4B8F6149B48062B6BD91772"
    ARCH="$(dpkg --print-architecture)"

    case "$ARCH" in
        amd64) SUITE=stable ;;
        arm64) SUITE=preview; echo "Warning: ARM64 preview support is experimental." ;;
        *) echo "Unsupported architecture: $ARCH"; exit 1 ;;
    esac

    KEY="$(mktemp)"
    trap 'rm -f "$KEY"' EXIT

    curl -fsSL "$BASE/cfx-audio.gpg" -o "$KEY"

    ACTUAL="$(gpg --batch --show-keys --with-colons "$KEY" |
        awk -F: '$1=="pub"{p=1;next} $1=="fpr"&&p{print $10;p=0}')"

    if [[ "$ACTUAL" != "$FPR" ]]; then
        echo "Signing key verification failed."
        exit 1
    fi

    sudo install -Dm644 "$KEY" /etc/apt/keyrings/cfx-audio.gpg

    sudo tee /etc/apt/sources.list.d/cfx-audio.sources >/dev/null <<EOF
Types: deb
URIs: $BASE/
Suites: $SUITE
Components: main
Architectures: $ARCH
Signed-By: /etc/apt/keyrings/cfx-audio.gpg
EOF

    sudo apt update
    sudo apt install cfx-audio
)
```

Existing AMD64 preview users can run the same setup block to switch to stable without uninstalling or resetting their settings. ARM64 users remain on preview; the experimental 1.0.0 ARM64 package is also available from GitHub Releases.

Once the repository is registered, install or update CFX Audio through your normal package manager:

```bash
sudo apt update
sudo apt install cfx-audio
```

[APT installation page](https://joesparkx-software.github.io/CFX-Audio-APT/) · [Full installation, updates and removal guide](https://github.com/JoeSparkx-Software/CFX-Audio/wiki/Installation-and-Updates)

### Other installation methods

| Format | Architecture | Status |
| --- | --- | --- |
| DEB (manual download) | amd64 | Native package |
| RPM | x86_64 | Native package |
| Arch Linux package | x86_64 | Experimental |
| AppImage | x86_64 | Experimental portable package |
| DEB | arm64 | Experimental; native hardware testing needed |

Visit [GitHub Releases](https://github.com/JoeSparkx-Software/CFX-Audio/releases) to download signed release assets. Follow the [distribution-specific installation instructions](https://github.com/JoeSparkx-Software/CFX-Audio/wiki/Installation-and-Updates). AppImage does not include native COSMIC applet registration or automatic startup at login.

### Release authenticity and integrity

Official releases provide signed SHA256 checksums. The published signing key fingerprint is:

```text
6968 31E2 9CEB 5954 E4B8 F614 9B48 062B 6BD9 1772
```

From Alpha 5.2, approved CI releases use a dedicated signing subkey. Refresh the public certificate from the official release if verifying signatures with an older copy. The primary fingerprint above is unchanged. Verify the signature and the exact package checksum before installing a manually downloaded package. GitHub may replace the `~` in Alpha 5.2 Debian asset filenames with a dot; restore the filename listed in `SHA256SUMS` locally before running the checksum check, without changing the package contents or manifest. See the [verification instructions](https://github.com/JoeSparkx-Software/CFX-Audio/wiki/Installation-and-Updates#release-authenticity-and-integrity).

### First-time audio setup

1. Launch **CFX Audio Control Centre**.
2. Choose **CFX Audio** as the system playback output.
3. Select your physical playback device inside CFX Audio.

Automatic routing can optionally be enabled under Settings → Audio; restart the engine to apply the change. Automatic routing is disabled by default.

[Getting started and backing up settings](https://github.com/JoeSparkx-Software/CFX-Audio/wiki/Getting-Started)

## Documentation

The [CFX Audio Wiki](https://github.com/JoeSparkx-Software/CFX-Audio/wiki/) contains detailed user documentation.

| User guides | Developer guides |
| --- | --- |
| [Installation and updates](https://github.com/JoeSparkx-Software/CFX-Audio/wiki/Installation-and-Updates) | [Development and contributing](https://github.com/JoeSparkx-Software/CFX-Audio/wiki/Development-and-Contributing) |
| [Getting started](https://github.com/JoeSparkx-Software/CFX-Audio/wiki/Getting-Started) | [Command-line reference](https://github.com/JoeSparkx-Software/CFX-Audio/wiki/Command-Line) |
| [Control Centre](https://github.com/JoeSparkx-Software/CFX-Audio/wiki/Control-Centre) | [Packaging and releases](https://github.com/JoeSparkx-Software/CFX-Audio/wiki/Packaging-and-Releases) |
| [COSMIC applet](https://github.com/JoeSparkx-Software/CFX-Audio/wiki/COSMIC-Applet) | [Architecture and DSP](https://github.com/JoeSparkx-Software/CFX-Audio/wiki/Architecture-and-DSP) |
| [Troubleshooting](https://github.com/JoeSparkx-Software/CFX-Audio/wiki/Troubleshooting) | [Applet development](docs/APPLET_DEVELOPMENT.md) |
| [Compatibility and testing](https://github.com/JoeSparkx-Software/CFX-Audio/wiki/Compatibility-and-Testing) | [Testing checklist](docs/TESTING.md) |
| [Frequently asked questions](https://github.com/JoeSparkx-Software/CFX-Audio/wiki/FAQ) | [Roadmap](ROADMAP.md) |

Version-specific build, packaging and testing documentation remains in [docs/](docs/).

## Development status

CFX Audio 1.0.0 is the first stable release for AMD64 native DEB and RPM packages, promoting the Alpha 5.2 code after several days of maintainer use without reported regressions. This is not a guarantee of compatibility with every Linux desktop or audio device. Arch, AppImage and ARM64 packages remain experimental.

Alpha 5 introduced native applet management, ten colour themes, X11 compatibility defaults, experimental ARM64 Debian packages and signed APT distribution.

Alpha 5.1 addresses inconsistent listening volume by synchronising controls with the selected physical audio output and removing redundant gain in the CFX audio path. Wider device and desktop regression testing is ongoing.

[Alpha 5.2](https://github.com/JoeSparkx-Software/CFX-Audio/releases/tag/v0.1.0-alpha.5.2) adds bounded automatic engine recovery when startup routing cannot be confirmed following a cold boot. It is the first release built and signed through the protected automated release pipeline.

Pop!_OS/COSMIC is the primary development environment. Broader Linux desktop and hardware validation is ongoing. Wayland is preferred; see the [graphics troubleshooting guide](https://github.com/JoeSparkx-Software/CFX-Audio/wiki/Troubleshooting) for X11 compatibility. Flatpak and Snap are not currently planned.

Consult the [compatibility reports](https://github.com/JoeSparkx-Software/CFX-Audio/wiki/Compatibility-and-Testing), [roadmap](ROADMAP.md) and [releases](https://github.com/JoeSparkx-Software/CFX-Audio/releases) for current progress.

## Contributing

Community testing, bug reports and contributions are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md), consult the [development guide](docs/DEVELOPMENT.md) and share feedback through [Issues](https://github.com/JoeSparkx-Software/CFX-Audio/issues) or [Discussions](https://github.com/JoeSparkx-Software/CFX-Audio/discussions). Native ARM64 hardware testers are particularly welcome.

## Support development

CFX Audio is completely free and open source. Donations are optional; no audio enhancement features are paywalled.

<a href="https://ko-fi.com/joesparkx">
  <img src="assets/branding/kofi/support_me_on_kofi_blue.png" width="230" alt="Support me on Ko-fi">
</a>

## Acknowledgements and licence

CFX Audio builds on the open-source [FxSound DSP engine](https://github.com/fxsound2/fxsound-app). Thanks to the original developers, Linux integration contributors and wider open-source community. CFX Audio retains upstream attribution and original licence notices while providing its own Linux architecture, interface and branding.

See [full acknowledgements](docs/ACKNOWLEDGEMENTS.md) and [project architecture](https://github.com/JoeSparkx-Software/CFX-Audio/wiki/Architecture-and-DSP).

CFX Audio is an independent community project, not affiliated with, sponsored by or endorsed by System76. COSMIC™ is a trademark of System76.

Licensed under the **GNU Affero General Public License, AGPL-3.0-or-later**. See [LICENSE](LICENSE).
