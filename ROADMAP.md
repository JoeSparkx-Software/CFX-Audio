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

## Desktop applet project

- Native COSMIC panel applet
- Compact popup controls
- Enhancement power control
- Preset selection
- Physical audio output selection
- Open main application
- Optional enablement through settings
- Shared engine control protocol
- Support for optional community-developed desktop integrations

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

## Future distribution

- Additional conventional package formats
- Flatpak packaging after wider stability testing
- Project website and release documentation
- Community contribution and maintainer workflows

Development priorities may change in response to testing and
community feedback.
