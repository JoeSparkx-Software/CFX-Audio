<p align="center">
  <img src="assets/icons/cfx-audio.svg" width="128" alt="CFX Audio logo">
</p>

<h1 align="center">CFX Audio</h1>

<p align="center">
  Native, system-wide audio enhancement for Linux<br>
  Developed by JoeSparkx Software
</p>

---

## What is CFX Audio?

CFX Audio (CFX) is a free and open-source audio enhancement application for Linux, designed to improve and customise the sound of your music, games, films and everyday audio.

Built with the COSMIC desktop environment as its initial priority, CFX aims to provide a consistent experience across other Linux desktop environments. It combines an established DSP foundation with a purpose-built Linux application architecture, its own visual identity and native system audio integration.

CFX Audio is an independent community project and is not affiliated
with, sponsored by or endorsed by System76.

COSMIC™ is a trademark of System76.

### Acknowledgements

CFX Audio would not have been possible without the open-source FxSound DSP engine. Our thanks go to the FxSound developers, the contributors who helped establish its Linux compatibility, and the wider open-source community.

- [FxSound website](https://www.fxsound.com)
- [FxSound source code](https://github.com/fxsound2/fxsound-app)
- [Full acknowledgements](docs/ACKNOWLEDGEMENTS.md)

## Features

### Audio enhancement

- System-wide audio processing through PipeWire
- Fidelity and clarity enhancement
- Ambience
- Surround enhancement
- Dynamic boost
- Bass enhancement
- Native system volume and mute integration

### Equalizer

- Adjustable 5, 10, 15, 20 and 31-band equalizer
- Independent frequency and gain adjustment
- Balance and master gain controls
- Filter Q and volume levelling
- Real-time spectrum visualisation

### Presets

- Factory sound profiles
- Custom preset creation, overwriting, renaming and deletion
- Persistent sound configuration
- Presets independent of physical playback devices

### Audio device management

- Physical output device selection
- Bluetooth audio device detection
- Automatic fallback when an active output disconnects
- Optional automatic system audio routing
- Restoration of the previous output during normal shutdown

### Desktop integration

- Native Rust/libcosmic graphical application: **CFX Audio Control Centre**
- Ten selectable colour themes with shared metallic SVG branding
- Renderer selection and automatic X11 software OpenGL compatibility mode
- Background audio engine
- Audio enhancement continues when the GUI is closed
- Optional startup at login
- Configurable visualizer refresh and reduced motion mode
- Stable and preview update channels
- Native COSMIC panel applet
- Applet management with desktop detection, provider selection and persistent COSMIC panel registration

### Native COSMIC applet

The optional native applet provides:

- Enhancement enable/disable control
- System volume (0–150%) and mute controls
- Physical output device selection
- Factory and custom preset selection
- Open Control Centre
- About information

The applet communicates with the existing background engine.
It does not create a separate DSP processing instance.

#### Adding the COSMIC applet

Install a native CFX Audio package, then open **CFX Audio Control Centre → Settings → Applets**.

1. Select **CFX Audio - Cosmic / Wayland** from the applet provider dropdown.
2. Choose an available panel or dock.
3. Select **Start applet** to register it with COSMIC.
4. Select **Stop applet** to remove the registration, or **Refresh status** to read the current panel configuration.

Registration is retained by COSMIC across desktop sessions. Stopping the applet does not stop audio processing. You can also add or remove it through COSMIC Settings → Panel or Dock → Applets. Applet integration is not included in portable AppImage mode.

COSMIC/Wayland is the only officially managed applet backend. Community-developed integrations can advertise their compatibility for discovery, but require their own desktop management implementation. A detected desktop entry does not prove that a community applet is runnable.

#### Colour themes

Choose **Settings → General → Colour theme**. CFX Original is the default; alternatives are Cosmic, Mint, Ubuntu, Fedora, Arch, openSUSE, Debian, Crimson & Blue and Monochrome. These are CFX's own distro-inspired palettes, not official distribution themes.

The Control Centre applies the palette after saving the preference, including the sliders, equalizer, spectrum visualizer and in-app logo. The native COSMIC applet reads the same saved preference. The application launcher uses the original pink/cyan metallic logo, while the applet's panel icon remains monochrome.

## How it works

The audio engine runs independently of the graphical interface. Applications send audio to the CFX Audio virtual PipeWire output. The engine processes that audio and forwards it to the selected physical playback device.

```mermaid
flowchart LR
    A[Linux applications] --> B[CFX virtual audio device]
    B --> C[DSP processing]
    C --> D[Physical audio output]
    E[Control Centre] <-->|Local IPC| C
    F[COSMIC applet] <-->|Shared engine client| C
```

Closing the graphical interface does not stop audio processing. The interface can be reopened whenever sound settings need to be adjusted.

## Development status

CFX Audio is in public alpha. This documentation covers the Alpha 5 feature set; check [GitHub Releases](https://github.com/JoeSparkx-Software/CFX-Audio/releases) for the latest published version. CI artifacts are development builds, not approved or signed public releases.

Alpha 5 adds native COSMIC applet management, a provider-discovery registry, selectable colour themes, neon-metallic branding, the Control Centre name, explicit renderer preferences and experimental ARM64 Debian packaging infrastructure.

The core audio engine, graphical controls, presets, equalizer and PipeWire integration are operational. Alpha releases may contain bugs; wider hardware and desktop validation is ongoing.

### Desktop compatibility

| Environment | Testing status |
| --- | --- |
| Pop!_OS / COSMIC | Primary development environment; native applet available |
| Ubuntu / GNOME | Previously tested |
| Kubuntu / KDE Plasma | Community report: Alpha 4 DEB and AppImage working on Kubuntu 26.10 |
| Fedora / KDE Plasma | Previously tested |
| Linux Mint / Cinnamon (X11) | Physical Mint 22.3 legacy Radeon laptop: software OpenGL corrected observed graphical corruption; spectrum visualizer did not render in that test |
| Linux Mint / Cinnamon (Wayland) | Later maintainer test reported working GUI on the laptop |

These reports are not a guarantee for every hardware configuration or Alpha 5 build. Applet support is separate from Control Centre compatibility.

### Graphics compatibility

**Wayland is the preferred session.** Under Automatic renderer mode, Alpha 5 selects software OpenGL on X11 and leaves the normal renderer selection in place on Wayland. A compatibility notice appears when software mode is automatically activated on X11, unless explicitly overridden.

Go to **Settings → Appearance → Graphics renderer** to choose Automatic, Vulkan, OpenGL or Software OpenGL. Restart only the Control Centre to apply a change; background audio processing can continue.

Explicit launch overrides remain available:

```bash
LIBGL_ALWAYS_SOFTWARE=1 WGPU_BACKEND=gl cfx-audio
WGPU_BACKEND=gl cfx-audio
WGPU_BACKEND=vulkan cfx-audio
```

Hardware OpenGL or Vulkan may not work on every system. Software rendering may have higher CPU usage or visualizer limitations. See [development documentation](docs/DEVELOPMENT.md) for diagnostics.

### Planned development

- Extended audio stability, hardware and desktop compatibility testing
- Community-maintained applets for other desktops
- Additional Arch and AppImage lifecycle validation
- Physical ARM64 hardware and DSP testing
- Continued Wayland-first compatibility and visualizer investigation

Flatpak and Snap are not currently planned. See the [project roadmap](ROADMAP.md) and [testing guide](docs/TESTING.md) for verification priorities and how to help.

## Installation

Install through the official signed APT repository on compatible Debian-based distributions, or download packages from [GitHub Releases](https://github.com/JoeSparkx-Software/CFX-Audio/releases).

| Distribution format | Architecture | Status |
| --- | --- | --- |
| DEB | amd64 (x86_64) | Official native package |
| RPM | x86_64 | Official native package |
| Arch Linux package | x86_64 | Experimental; desktop validation ongoing |
| AppImage | x86_64 | Experimental portable package |
| DEB | arm64 (AArch64) | Experimental build target; native hardware testing needed |

Download only packages available for your architecture on the release page. ARM64 builds are not yet confirmed on physical ARM64 audio hardware. See [packaging documentation](docs/PACKAGING.md) for limitations.

### Ubuntu, Pop!_OS and compatible Debian-based distributions

#### Install from the APT repository

The official signed CFX Audio APT repository is the recommended installation
method for compatible Debian-based distributions.

- AMD64 (x86_64): supported package architecture.
- ARM64 (AArch64): experimental; native hardware testing is ongoing.
- Current release channel: `preview`.

Ensure `curl` and `gnupg` are installed (`sudo apt install curl gnupg`),
then run the following in Bash:

```bash
(
    set -euo pipefail

    BASE="https://joesparkx-software.github.io/CFX-Audio-APT"
    FPR="696831E29CEB5954E4B8F6149B48062B6BD91772"
    ARCH="$(dpkg --print-architecture)"

    case "$ARCH" in
        amd64) ;;
        arm64) echo "Warning: ARM64 support is experimental." ;;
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
Suites: preview
Components: main
Architectures: $ARCH
Signed-By: /etc/apt/keyrings/cfx-audio.gpg
EOF

    sudo apt update
    sudo apt install cfx-audio
)
```

Future CFX Audio updates are available through your normal package manager:

```bash
sudo apt update
sudo apt upgrade
```

Only preview releases are currently published. The packages require compatible
system libraries, including glibc 2.39 or newer, PipeWire and systemd;
older distributions may not be compatible.

APT repository registration, package download and reinstallation have been tested on Pop!_OS (amd64).
Fresh installation, upgrades between versions and physical ARM64 testing remain
verification priorities.

Repository: [CFX Audio APT](https://github.com/JoeSparkx-Software/CFX-Audio-APT)

#### Manual DEB installation

After verifying the release checksums, run the applicable command from a directory containing a single matching package:

```bash
sudo apt install ./cfx-audio_*_amd64.deb
```

For an experimental ARM64 release asset, if available:

```bash
sudo apt install ./cfx-audio_*_arm64.deb
```

### Fedora

Import the release signing key after verifying its fingerprint as described below.

```bash
sudo rpmkeys --import RPM-GPG-KEY-CFXAudio.asc
rpmkeys --checksig cfx-audio-*.x86_64.rpm
sudo dnf install ./cfx-audio-*.x86_64.rpm
```

### Arch Linux (experimental)

```bash
sudo pacman -U ./cfx-audio-*-x86_64.pkg.tar.zst
```

### AppImage (experimental)

```bash
chmod +x ./CFX-Audio-*-x86_64.AppImage
./CFX-Audio-*-x86_64.AppImage
```

The AppImage uses host PipeWire and systemd user services; it is not a sandbox. It does not install the native COSMIC applet or support automatic engine startup at login. Keep the AppImage at a stable path while its engine is running.

### Release authenticity and integrity

Official release downloads include signed SHA256 checksums and
a digitally signed RPM package.

Release signing key fingerprint:

```text
6968 31E2 9CEB 5954 E4B8 F614 9B48 062B 6BD9 1772
```

Download the release assets into the same directory.

Display the public key fingerprint:

```bash
gpg --show-keys --fingerprint RPM-GPG-KEY-CFXAudio.asc
```

Confirm that the fingerprint matches the project's published signing
key fingerprint before importing the key.

```bash
gpg --import RPM-GPG-KEY-CFXAudio.asc
gpg --verify SHA256SUMS.asc SHA256SUMS
sha256sum --ignore-missing -c SHA256SUMS
```

Check that the signature is valid, belongs to the expected signing key
and that your downloaded package is listed as OK before installation.

### Building from source

Developers can consult the [development documentation](docs/DEVELOPMENT.md)
for source build instructions and the
[command-line reference](docs/COMMAND_LINE_OPTIONS.md) for engine controls.

### Migrating from the original alpha.1

CFX Audio was renamed from Cosmic Audio FX to establish an independent
project identity.

Before installing CFX Audio, close the previous application and stop
its background service:

```bash
systemctl --user disable --now cosmic-audio-fx.service
```

Remove the previous package using your distribution's package manager:

- Debian-based distributions: `sudo apt remove cosmic-audio-fx`
- Fedora: `sudo dnf remove cosmic-audio-fx`

To preserve existing preferences and presets, copy the retained
configuration before launching CFX Audio for the first time:

```bash
CONFIG="${XDG_CONFIG_HOME:-$HOME/.config}"

install -d -m 700 "$CONFIG/cfx-audio"

for name in settings.json presets.json appearance.json updates.json; do
    if [ -f "$CONFIG/cosmic-audio-fx/$name" ] &&
       [ ! -e "$CONFIG/cfx-audio/$name" ]; then
        cp -p -- "$CONFIG/cosmic-audio-fx/$name"             "$CONFIG/cfx-audio/$name"
    fi
done
```

Existing CFX Audio settings will not be overwritten. The original
configuration remains available as a backup.

After installation, select CFX Audio as your audio output and
re-enable startup at login if desired.

### First-time audio setup

After installing and launching CFX Audio:

1. Open your desktop environment's system sound settings.
2. Select **CFX Audio** as the system audio output.
3. Select your desired physical playback device within CFX Audio.

Automatic routing is disabled by default to respect your existing
system audio configuration.

To enable automatic routing:

1. Open CFX Audio settings.
2. Select **Audio**.
3. Enable **Automatic routing**.
4. Restart the audio engine.

CFX Audio will then automatically become the system output
whenever its audio engine starts.

Optionally enable **Start at login** under General settings.

Closing the Control Centre or removing a panel applet does not stop audio enhancement.
Stopping the audio engine normally restores the previous system output.

## Contributing

Community contributions, feedback, bug reports and testing are welcome.

Please read [CONTRIBUTING.md](CONTRIBUTING.md) for the project's development workflow and contribution requirements.

## Support development

CFX Audio is completely free and open-source software. Donations are entirely optional and help support continued development, testing and maintenance. No sound enhancement features are locked behind payment.

<a href="https://ko-fi.com/joesparkx">
  <img src="assets/branding/kofi/support_me_on_kofi_blue.png" width="230" alt="Support me on Ko-fi">
</a>

## Project origins and original development

CFX Audio originates from the open-source FxSound project, but is not a direct recreation of its Windows application.

### Inherited and adapted technology

- FxSound's DfxDsp digital signal processing engine
- The original DSP effect algorithms
- Factory audio preset resources
- Relevant supporting audio and DSP utility code
- Community Linux compatibility and PipeWire groundwork

### CFX Audio development

- Native Linux application architecture
- Rust/libcosmic graphical interface
- Original CFX branding, visual design and layout
- Independent application theme
- Native engine control layer
- Local Unix socket IPC protocol and Rust client
- Interactive equalizer controls and geometry
- Spectrum analysis and visualisation implementation
- Expanded Linux audio device management
- Native volume integration and device fallback improvements
- Persistent application configuration
- Custom preset management
- Background engine lifecycle and service management
- Linux startup and routing controls
- Appearance and accessibility settings
- GitHub release update management
- Automated native and Rust testing
- Native COSMIC applet implementation
- Desktop-independent applet controller
- Shared graphical theme and configurable colour palettes
- Desktop applet provider discovery and COSMIC management
- Arch, experimental AppImage and ARM64 Debian packaging infrastructure

CFX Audio builds upon its upstream foundations while providing a separately developed Linux application and user experience. It is an independent open-source project and is not the official Windows FxSound application.

## Licence

CFX Audio is distributed under the GNU Affero General Public License, AGPL-3.0-or-later.

See [LICENSE](LICENSE) for the full licence. Original upstream copyright notices and third-party licensing requirements are retained.
