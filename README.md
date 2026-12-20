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

- Native Rust/libcosmic graphical interface
- Independent CFX Audio visual theme
- Background audio engine
- Audio enhancement continues when the GUI is closed
- Optional startup at login
- Configurable visualizer refresh and reduced motion mode
- Stable and preview update channels
- Native COSMIC panel applet
- Shared CFX branding between the main interface and applet

### Native COSMIC applet

The optional native applet provides:

- Enhancement enable/disable control
- System volume and mute controls
- Physical output device selection
- Factory and custom preset selection
- Main application launch
- About information

The applet communicates with the existing background engine.
It does not create a separate DSP processing instance.

## How it works

The audio engine runs independently of the graphical interface. Applications send audio to the CFX Audio virtual PipeWire output. The engine processes that audio and forwards it to the selected physical playback device.

```mermaid
flowchart LR
    A[Linux applications] --> B[CFX virtual audio device]
    B --> C[DSP processing]
    C --> D[Physical audio output]
    E[Rust GUI] <-->|Local IPC| C
    F[COSMIC applet] <-->|Shared engine client| C
```

Closing the graphical interface does not stop audio processing. The interface can be reopened whenever sound settings need to be adjusted.

## Development status

**Current public release: 0.1.0-alpha.4 — Public Alpha**

Alpha 4 introduces the native COSMIC applet, shared graphical
theme and expanded Linux distribution packages.

Alpha 5 will introduce integrated applet management within the
main CFX Audio application.

Development CI artifacts are not equivalent to approved public releases.

CFX Audio is undergoing community testing. The core audio engine,
graphical interface, presets, equalizer and system audio integration
are operational.

Alpha releases may contain bugs and compatibility issues. Feedback
from the Linux community is particularly welcome.

### Desktop compatibility

| Environment | Testing status |
| --- | --- |
| Pop!_OS / COSMIC | Primary development and testing environment |
| Ubuntu / GNOME | Successfully tested |
| Kubuntu / KDE Plasma | Successfully tested following icon compatibility fixes |
| Fedora / KDE Plasma | Successfully tested |
| Linux Mint / Cinnamon (X11) | Physical Mint 22.3 hardware: controls and taskbar icon verified; software OpenGL resolves observed corruption; spectrum visualiser not rendering in compatibility mode |

Testing across additional hardware and distributions is ongoing. A mouse interaction issue was previously observed in an X11 virtual machine, but was not reproduced on the physical Mint 22.3 laptop. Wayland on Mint has not yet been verified.

### Legacy graphics troubleshooting

On a physical Linux Mint 22.3 Cinnamon/X11 laptop with AMD Radeon R4/R5 graphics and the legacy `radeon` kernel driver, GUI corruption persisted intermittently with hardware OpenGL, including after a fresh reboot. Software OpenGL rendered the interface correctly, with a slightly slower launch but responsive controls.

Alpha.3 automatically selects software OpenGL when every detected DRM card uses the legacy Radeon driver. Unknown, mixed and newer GPU configurations keep the normal renderer selection. Explicit `WGPU_BACKEND` or `LIBGL_ALWAYS_SOFTWARE` settings are respected.

To reproduce the tested workaround manually after closing the GUI:

```bash
LIBGL_ALWAYS_SOFTWARE=1 WGPU_BACKEND=gl cfx-audio
```

To test hardware OpenGL explicitly, use `WGPU_BACKEND=gl cfx-audio`. These per-launch overrides do not change the background audio engine. The Cinnamon taskbar icon was verified on the physical laptop after adding `StartupWMClass=cfx-audio`.

**Known limitation:** The spectrum visualiser did not render during the software OpenGL test on this laptop. The cause is not yet confirmed; visualiser investigation is deferred. Wider graphics and audio testing remains ongoing.

If reporting a graphics issue, include your distribution, session type and graphics details:

```bash
cat /etc/os-release; echo "$XDG_SESSION_TYPE"; inxi -Gxx
```

The `inxi` utility may need to be installed on other distributions.

### Planned development

- Community alpha and beta testing
- Extended audio stability and hardware compatibility testing
- Complete native COSMIC applet management and lifecycle testing
- Optional community-developed applets for other desktop environments
- Arch Linux package validation
- Experimental AppImage testing
- Continued renderer compatibility and appearance improvements

Flatpak is not currently planned. ARM64 development is welcome
where community contributors can provide suitable hardware testing.

See the [project roadmap](ROADMAP.md) for further details.

## Installation

Download packages from [GitHub Releases](https://github.com/JoeSparkx-Software/CFX-Audio/releases).

Alpha 4 provides native x86_64 packages and experimental distribution formats.

| Distribution format | Status |
| --- | --- |
| DEB | Official native package |
| RPM | Official native package |
| Arch Linux package | Available; desktop validation ongoing |
| AppImage | Experimental portable package |

All current build targets use x86_64.

See [packaging documentation](docs/PACKAGING.md) for development
artifacts, portable-mode limitations and additional formats.

### Ubuntu, Pop!_OS and compatible Debian-based distributions

```bash
sudo apt install ./cfx-audio_0.1.0~alpha4_amd64.deb
```

### Fedora

Import the release signing key after verifying its fingerprint as
described below.

```bash
sudo rpmkeys --import RPM-GPG-KEY-CFXAudio.asc
rpmkeys --checksig cfx-audio-0.1.0-0.1.alpha4.fc44.x86_64.rpm
sudo dnf install ./cfx-audio-0.1.0-0.1.alpha4.fc44.x86_64.rpm
```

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

Closing the graphical interface does not stop audio enhancement.
Stopping the audio engine restores the previous system output.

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
- Shared graphical theme
- Arch and experimental AppImage packaging infrastructure

CFX Audio builds upon its upstream foundations while providing a separately developed Linux application and user experience. It is an independent open-source project and is not the official Windows FxSound application.

## Licence

CFX Audio is distributed under the GNU Affero General Public License, AGPL-3.0-or-later.

See [LICENSE](LICENSE) for the full licence. Original upstream copyright notices and third-party licensing requirements are retained.
