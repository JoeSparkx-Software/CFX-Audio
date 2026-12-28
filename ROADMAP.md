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
- [x] Initial maintainer Wayland GUI test on the Mint laptop (wider validation pending)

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
- [x] Community-reported Alpha 4 AppImage and DEB success on Kubuntu 26.10
- [ ] Validate AppImage on a clean system without a native installation
- [ ] Verify installation, upgrade, removal and audio restoration
- [x] Publish Alpha 4

## Alpha 5: Applet management and appearance

- [x] Dedicated Applets settings page
- [x] Desktop and session detection
- [x] Provider selection and compatibility metadata
- [x] Native COSMIC installation and panel registration status
- [x] Native COSMIC Start and Stop controls
- [x] Persistent activation design using COSMIC panel configuration
- [x] Community provider discovery without executing third-party commands
- [x] Renderer preference: Automatic, Vulkan, OpenGL or Software OpenGL
- [x] Automatic software OpenGL on X11 with compatibility notice
- [x] Ten built-in colour themes and persistent preferences
- [x] Shared palette infrastructure for Control Centre and COSMIC applet
- [x] Neon-metallic CFX logo and Control Centre rebranding
- [x] Dropdown borders, settings section hierarchy and window sizing
- [x] Experimental native ARM64 CI and Debian packaging infrastructure
- [ ] Packaged theme synchronisation and restart regression testing
- [ ] Verify persistent COSMIC applet start/stop and placement on packaged build
- [ ] Verify packaged X11 defaults on physical hardware and investigate visualizer
- [ ] Test Alpha 5 ARM64 build on physical audio hardware
- [x] Final version bump, signed release assets and release approval
- [x] Publish Alpha 5
- [x] Extend release signing infrastructure for ARM64 packages

## Post-Alpha 5: APT distribution

- [x] Separate GitHub Pages APT repository and signed preview metadata
- [x] AMD64 and experimental ARM64 Alpha 5 DEBs published
- [x] AMD64 repository registration, authenticated download and reinstallation
- [x] Public README, release notes and website installation guide
- [x] Maintainer publishing script and release checklist
- [x] Check-only publishing script validated against the signed Alpha 5 release using the maintainer's real signing key
- [x] Publish Alpha 5.1 using the publishing script and verify the live AMD64 APT upgrade
- [x] End-to-end AMD64 APT upgrade from Alpha 5 to Alpha 5.1
- [x] Publish Alpha 5.2 with the refreshed public certificate; validate both architecture indexes and live AMD64 upgrade
- [ ] Fresh APT installation
- [ ] Physical ARM64 installation and audio validation
- [ ] Consider stable channel and archive retention / metadata refresh policy

## Post-Alpha 5 compatibility and appearance polish

- [ ] Broader desktop compatibility and audio stability testing
- [ ] Explore capability-based graphics backend selection where useful
- [ ] Explore custom accent colours and additional theme presets
- [ ] Check contrast, readability and accessibility across themes and desktops
- [ ] Refine desktop integration based on community feedback
- [ ] Community-led lifecycle adapters for additional applet providers

## Alpha 5.1: Audio volume hotfix

- [x] Identify independent virtual and physical listening gain
- [x] Synchronise CFX controls with the selected physical device route
- [x] Remove redundant listening gain from engine playback
- [x] Initial maintainer listening test on Ryzen analogue output
- [x] Successful x86_64 and experimental ARM64 CI builds for the hotfix
- [ ] Complete volume, mute, device switching and restart regression tests
- [x] Publish signed Alpha 5.1 packages and update the APT preview repository

## Alpha 5.2: Startup routing hotfix and release signing

- [x] Reproduce intermittent silent audio after cold boot with automatic routing enabled
- [x] Allow five seconds for routing confirmation and exit for service retry if unconfirmed
- [x] Bound service retries for native and portable engines
- [x] Confirm cold-boot recovery on maintainer development engine
- [x] Configure a dedicated revocable CI signing subkey; keep the primary private key outside CI
- [x] Restrict signing to a protected release environment with manual approval
- [x] Build all five package formats in one release workflow; verify package signatures and signed checksums
- [x] Produce one downloadable signed release artifact after CI validation
- [x] Publish Alpha 5.2 and upgrade through signed APT preview
- [ ] Repeat cold-boot tests on the installed Alpha 5.2 package and other desktops

## Alpha 6: Release engineering

- [ ] Normalise Debian release asset filenames before signing checksums to avoid GitHub replacing tildes; retain the canonical Debian version in package metadata and APT pool names
- [ ] Add regression coverage for release filename and checksum verification, including downloads from GitHub Releases
- [ ] Review signing-subkey expiry, rotation and revocation procedures
- [ ] Retain manual release approval and APT metadata signing with the primary key

## Future integrations (exploratory)

- [ ] Review FxSound's Model Context Protocol (MCP) functionality and assess its suitability for CFX Audio on Linux
- [ ] Consider optional, explicitly enabled local MCP integration through the existing engine control interface, with a narrowly scoped set of audio controls and a security review
- [ ] Evaluate compatibility, licensing and maintenance implications before committing to implementation

## Linux release readiness and 1.0.0

- [ ] Validate the AMD64 DEB and RPM packages on supported distributions, including upgrades, removal and normal audio restoration
- [ ] Establish a signed Fedora DNF repository and validate installation and upgrades
- [ ] Promote validated AMD64 native packages from preview to stable when testing supports it
- [ ] Keep Arch, AppImage and ARM64 packages experimental pending wider validation

1.0.0 promotes the Alpha 5.2 application code to stable following several days of maintainer use without reported bugs. Broader distribution and hardware validation remains open.

## Future research: macOS feasibility

Target investigation in approximately mid-January 2027, after Linux release readiness work and before independent DSP engine research.

- [ ] Assess Core Audio integration, permissions, device switching and safe audio restoration
- [ ] Identify reusable DSP and Rust components and isolate platform-specific audio backends
- [ ] Evaluate native Control Centre and menu bar integration
- [ ] Build and test Apple Silicon artifacts using macOS CI
- [ ] Validate audio and desktop integration on a physical Apple Silicon Mac
- [ ] Investigate Intel compatibility where practical, without committing to legacy macOS support
- [ ] Evaluate direct distribution, signing and notarisation requirements

This is an exploratory target, not a supported platform or release commitment.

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
| DEB (x86_64) | Official native package; signed APT stable and preview repositories |
| RPM (x86_64) | Official native package |
| Arch Linux (x86_64) | Experimental native package; desktop validation ongoing |
| AppImage (x86_64) | Experimental portable distribution |
| Flatpak | Not currently planned |
| Snap | Not currently planned |
| DEB (ARM64/AArch64) | Experimental native CI build; community hardware testing requested |

Flatpak and Snap are not active development targets because of the additional
complexities surrounding sandboxed system audio, persistent services
and native desktop applet integration. Community-maintained solutions
may be considered in the future.

Native ARM64 compilation and automated tests have succeeded during initial CI development. Physical hardware audio, DSP and desktop validation are still required before ARM64 can be considered supported.

Future work includes:

- Additional conventional package formats where justified
- Potential signed DNF repository for Fedora
- Potential Arch User Repository contribution
- Project website and release documentation
- Community contribution and maintainer workflows

Development priorities may change in response to testing and
community feedback.
