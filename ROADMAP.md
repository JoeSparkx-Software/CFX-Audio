# CFX Audio Roadmap

## Initial alpha

- [x] Native PipeWire audio engine integration
- [x] Rust/libcosmic interface
- [x] Independent application theme
- [x] Interactive multiband equalizer
- [x] Spectrum visualizer
- [x] Device selection and Bluetooth fallback
- [x] System volume and mute integration
- [x] Automatic routing preferences
- [x] Background engine and service management
- [x] Persistent settings
- [x] Custom preset management
- [x] Appearance and accessibility preferences
- [x] Update checking
- [x] Project identity and support pages
- [x] Debian and RPM packaging
- [x] Initial clean installation and removal testing
- [ ] Extended stability testing
- [x] Initial alpha release

## Alpha compatibility fixes

- [x] Confirm Cinnamon controls on physical Mint 22.3 hardware
- [x] Identify software OpenGL workaround for legacy Radeon rendering corruption
- [x] Verify Cinnamon taskbar icon after launcher matching fix
- [x] Confirm automatic OpenGL environment selection on affected hardware
- [ ] Verify packaged automatic software OpenGL selection after a fresh restart
- [ ] Investigate missing spectrum visualiser during software OpenGL test
- [ ] Test Linux Mint Wayland session

## Beta development

- Broader Linux distribution testing
- GNOME and KDE Plasma compatibility testing
- Additional audio hardware testing
- Performance and reliability improvements
- Community bug reports and feedback
- Improved installation documentation

## Alpha 4: Native COSMIC applet

- [x] Desktop-independent applet controller
- [x] Native Rust/libcosmic panel applet
- [x] Native panel-anchored popup
- [x] Symbolic CFX Audio panel icon
- [x] Shared CFX graphical theme
- [x] Enhancement power control
- [x] System volume and mute controls
- [x] Volume range up to 150%
- [x] Factory and custom preset selection
- [x] Physical audio output selection
- [x] Main application launch action
- [x] About information
- [x] Integration into native package staging
- [ ] Persistent enablement and removal testing
- [x] Native Debian package upgrade and applet installation testing
- [ ] Wider physical desktop testing

COSMIC is the officially maintained native applet target.
Other desktop environments may be supported through optional
community-developed integrations using the shared applet infrastructure.

## Alpha 4: Distribution expansion

- [x] Debian package CI
- [x] Fedora RPM package CI
- [x] Experimental AppImage build infrastructure
- [x] Relocatable factory preset discovery
- [x] Portable engine lifecycle infrastructure
- [x] Arch Linux x86_64 package build infrastructure
- [ ] Validate Arch Linux desktop compatibility
- [ ] Validate AppImage on a clean system
- [ ] Verify installation, upgrade, removal and audio restoration
- [ ] Complete Alpha 4 release preparation

## Alpha 5: Applet management

- [ ] Dedicated Applets section in application settings
- [ ] Desktop environment detection
- [ ] Compatible applet selection
- [ ] Applet installation and running status
- [ ] Start and stop controls
- [ ] Persistent activation across desktop sessions
- [ ] Architecture for community-developed desktop applets

## Post-applet compatibility and appearance polish

- [ ] Capability-based automatic graphics backend selection (prefer hardware Vulkan, use hardware OpenGL when more suitable)
- [ ] Renderer preference in Appearance settings: Automatic, Vulkan, OpenGL or software OpenGL; apply on GUI restart without stopping the audio engine
- [ ] Selectable application themes and built-in colour schemes
- [ ] Explore custom accent colours and additional theme presets
- [ ] Check contrast, readability and accessibility across themes and supported desktops
- [ ] Refine visual consistency and desktop integration based on community feedback

## Future integrations (exploratory)

- [ ] Review FxSound's Model Context Protocol (MCP) functionality and assess its suitability for CFX Audio on Linux
- [ ] Consider optional, explicitly enabled local MCP integration through the existing engine control interface, with a narrowly scoped set of audio controls and a security review
- [ ] Evaluate compatibility, licensing and maintenance implications before committing to implementation

## Long-term research: independent DSP engine

- [ ] Investigate the feasibility of developing an original, native CFX Audio DSP engine to reduce reliance on the upstream FxSound engine
- [ ] Define an engine-independent processing interface and evaluate a modular architecture that can support both the existing DSP engine and an experimental alternative
- [ ] Research original equalisation, dynamics, bass enhancement, spatial effects and clarity processing implementations
- [ ] Establish objective audio quality, latency, CPU usage and real-time stability benchmarks before considering replacement
- [ ] Preserve compatibility with the existing PipeWire integration, control protocol and presets where practical
- [ ] Review applicable licensing, retain upstream attribution for inherited code, and clearly distinguish newly developed DSP from existing FxSound algorithms

This is a long-term research direction, not a commitment to replace the existing engine. FxSound remains the established DSP foundation while compatibility, usability and desktop integration mature.

## Distribution strategy

CFX Audio prioritises native system integration and reliable
system-wide audio processing.

| Format | Direction |
| --- | --- |
| DEB (x86_64) | Official native package |
| RPM (x86_64) | Official native package |
| Arch Linux (x86_64) | Native package under development |
| AppImage (x86_64) | Experimental portable distribution |
| Flatpak | Not currently planned |
| ARM64/AArch64 | Community-led development and hardware testing |

Flatpak is not an active development target because of the additional
complexities surrounding sandboxed system audio, persistent services
and native desktop applet integration. Community-maintained solutions
may be considered in the future.

ARM64 support requires physical hardware testing and DSP validation
before it can be considered a supported architecture.

Future work includes:

- Additional conventional package formats where justified
- Potential Arch User Repository contribution
- Project website and release documentation
- Community contribution and maintainer workflows

Development priorities may change in response to testing and
community feedback.
