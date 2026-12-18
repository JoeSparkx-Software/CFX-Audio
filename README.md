<p align="center">
  <img src="assets/icons/cosmic-audio-fx.svg" width="128" alt="Cosmic Audio FX logo">
</p>

<h1 align="center">Cosmic Audio FX</h1>

<p align="center">
  Native, system-wide audio enhancement for Linux<br>
  Developed by JoeSparkx Software
</p>

---

## What is Cosmic Audio FX?

Cosmic Audio FX (CFX) is a free and open-source audio enhancement application for Linux, designed to improve and customise the sound of your music, games, films and everyday audio.

Built with the COSMIC desktop environment as its initial priority, CFX aims to provide a consistent experience across other Linux desktop environments. It combines an established DSP foundation with a purpose-built Linux application architecture, its own visual identity and native system audio integration.

### Acknowledgements

Cosmic Audio FX would not have been possible without the open-source FxSound DSP engine. Our thanks go to the FxSound developers, the contributors who helped establish its Linux compatibility, and the wider open-source community.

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
- Independent Cosmic Audio FX visual theme
- Background audio engine
- Audio enhancement continues when the GUI is closed
- Optional startup at login
- Configurable visualizer refresh and reduced motion mode
- Stable and preview update channels

## How it works

The audio engine runs independently of the graphical interface. Applications send audio to the Cosmic Audio FX virtual PipeWire output. The engine processes that audio and forwards it to the selected physical playback device.

```mermaid
flowchart LR
    A[Linux applications] --> B[CFX virtual audio device]
    B --> C[DSP processing]
    C --> D[Physical audio output]
    E[Rust GUI] <-->|Local IPC| C
    F[Future desktop applets] <-.-> C
```

Closing the graphical interface does not stop audio processing. The interface can be reopened whenever sound settings need to be adjusted.

## Development status

**Current release: 0.1.0-alpha.1 — Public Alpha**

Cosmic Audio FX is undergoing community testing. The core audio engine,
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
| Linux Mint / Cinnamon | Known mouse interaction issue in an X11 virtual machine |

Testing across additional hardware and distributions is ongoing.
The Cinnamon issue has not yet been confirmed on physical hardware.

### Planned development

- Community alpha and beta testing
- Extended audio stability and hardware compatibility testing
- Optional native COSMIC panel applet
- Optional applets for additional desktop environments
- Additional distribution formats
- Flatpak distribution once the application is sufficiently mature

## Installation

Download packages from [GitHub Releases](https://github.com/JoeSparkx-Software/Cosmic-Audio-FX/releases).

The initial alpha provides native 64-bit x86 packages.

### Ubuntu, Pop!_OS and compatible Debian-based distributions

```bash
sudo apt install ./cosmic-audio-fx_0.1.0~alpha1_amd64.deb
```

### Fedora

Import the release signing key after verifying its fingerprint as
described below.

```bash
sudo rpmkeys --import RPM-GPG-KEY-CosmicAudioFX.asc
rpmkeys --checksig cosmic-audio-fx-0.1.0-0.1.alpha1.fc44.x86_64.rpm
sudo dnf install ./cosmic-audio-fx-0.1.0-0.1.alpha1.fc44.x86_64.rpm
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
gpg --show-keys --fingerprint RPM-GPG-KEY-CosmicAudioFX.asc
```

Confirm that the fingerprint matches the project's published signing
key fingerprint before importing the key.

```bash
gpg --import RPM-GPG-KEY-CosmicAudioFX.asc
gpg --verify SHA256SUMS.asc SHA256SUMS
sha256sum --ignore-missing -c SHA256SUMS
```

Check that the signature is valid, belongs to the expected signing key
and that your downloaded package is listed as OK before installation.

### Building from source

Developers can consult the [development documentation](docs/DEVELOPMENT.md)
for source build instructions and the
[command-line reference](docs/COMMAND_LINE_OPTIONS.md) for engine controls.

### First-time audio setup

After installing and launching Cosmic Audio FX:

1. Open your desktop environment's system sound settings.
2. Select **Cosmic Audio FX** as the system audio output.
3. Select your desired physical playback device within Cosmic Audio FX.

Automatic routing is disabled by default to respect your existing
system audio configuration.

To enable automatic routing:

1. Open Cosmic Audio FX settings.
2. Select **Audio**.
3. Enable **Automatic routing**.
4. Restart the audio engine.

Cosmic Audio FX will then automatically become the system output
whenever its audio engine starts.

Optionally enable **Start at login** under General settings.

Closing the graphical interface does not stop audio enhancement.
Stopping the audio engine restores the previous system output.

## Contributing

Community contributions, feedback, bug reports and testing are welcome.

Please read [CONTRIBUTING.md](CONTRIBUTING.md) for the project's development workflow and contribution requirements.

## Support development

Cosmic Audio FX is completely free and open-source software. Donations are entirely optional and help support continued development, testing and maintenance. No sound enhancement features are locked behind payment.

<a href="https://ko-fi.com/joesparkx">
  <img src="assets/branding/kofi/support_me_on_kofi_blue.png" width="230" alt="Support me on Ko-fi">
</a>

## Project origins and original development

Cosmic Audio FX originates from the open-source FxSound project, but is not a direct recreation of its Windows application.

### Inherited and adapted technology

- FxSound's DfxDsp digital signal processing engine
- The original DSP effect algorithms
- Factory audio preset resources
- Relevant supporting audio and DSP utility code
- Community Linux compatibility and PipeWire groundwork

### Cosmic Audio FX development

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
- Planned desktop applet integrations

Cosmic Audio FX builds upon its upstream foundations while providing a separately developed Linux application and user experience. It is an independent open-source project and is not the official Windows FxSound application.

## Licence

Cosmic Audio FX is distributed under the GNU Affero General Public License, AGPL-3.0-or-later.

See [LICENSE](LICENSE) for the full licence. Original upstream copyright notices and third-party licensing requirements are retained.
