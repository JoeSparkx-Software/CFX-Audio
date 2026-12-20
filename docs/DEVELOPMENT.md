# CFX Audio development

## Requirements

- Linux with PipeWire and WirePlumber
- Modern Rust toolchain
- C and C++17 compiler
- CMake 3.24 or later
- Ninja
- pkg-config
- PipeWire development headers
- nlohmann/json development headers
- Additional development dependencies required by libcosmic

Distribution-specific dependency lists will be documented
during package preparation and compatibility testing.

## Native engine build

From the repository root:

    cmake -S linux -B build-native -G Ninja -DCMAKE_BUILD_TYPE=Release
    cmake --build build-native -j "$(nproc)"

Run the native tests:

    ctest --test-dir build-native --output-on-failure

## Rust graphical interface

    cargo fmt --all
    cargo check --workspace
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace

Launch the graphical interface:

    cargo run -p cfx-audio

The GUI connects to an existing engine or attempts to start its
configured user service.

### Graphics compatibility

Alpha 5 Automatic renderer mode selects software OpenGL when `XDG_SESSION_TYPE=x11`. On Wayland it leaves normal renderer selection in place. Users can choose Automatic, Vulkan, OpenGL or Software OpenGL in Settings → Appearance → Graphics renderer. Restart the Control Centre to apply the selection.

An explicit `WGPU_BACKEND` takes precedence over the saved renderer preference, and an existing `LIBGL_ALWAYS_SOFTWARE` value is preserved.

For software OpenGL testing:

    LIBGL_ALWAYS_SOFTWARE=1 WGPU_BACKEND=gl cargo run -p cfx-audio

For explicit OpenGL testing:

    WGPU_BACKEND=gl cargo run -p cfx-audio

For Vulkan testing:

    WGPU_BACKEND=vulkan cargo run -p cfx-audio

For an installed release, substitute `cfx-audio` for `cargo run -p cfx-audio`. The physical Mint 22.3 software-rendering test had a slower startup, responsive controls and a non-rendering spectrum visualizer; the latter requires further investigation.

When reporting X11 window icon problems, use `xprop WM_CLASS` and click the Control Centre window. The existing app ID and X11 class have not been renamed with the display title.

### Colour themes

`cfx-ui-theme` owns the ten palette definitions, reusable widget styles, logo recolouring and the shared palette reader. The Control Centre saves its selected palette in `appearance.json` and applies the libcosmic application theme live after a successful save. The COSMIC applet reads the same palette on popup refresh. Keep the symbolic panel icon separate from the coloured logo.

The default installed launcher SVG is shared by the native packages and AppImage. Its original pink/cyan colours are not rewritten by the user's theme selection.

## Manual engine testing

If the background service is already running, stop it before
launching a manual engine instance:

    systemctl --user stop cfx-audio.service

Start the engine:

    ./build-native/cafx_audio_runner --manual-route

Select CFX Audio in the system audio settings when ready
to test processing.

Press Ctrl+C to stop the manually launched engine.

The explicit manual routing argument overrides the saved
automatic routing preference.

## User service

After installing the development service, it can be managed with:

    systemctl --user start cfx-audio.service
    systemctl --user stop cfx-audio.service
    systemctl --user restart cfx-audio.service
    systemctl --user status cfx-audio.service

Inspect logs:

    journalctl --user -u cfx-audio.service -f

## Project structure

| Directory | Purpose |
| --- | --- |
| dsp | Upstream and adapted DSP implementation |
| audiopassthru | Supporting audio utility code |
| linux | Linux audio backend and native build system |
| native | CFX engine, IPC, tools and control implementation |
| crates/audio-core | Rust engine client and shared models |
| crates/cfx-audio | Control Centre, renderer preferences and applet lifecycle adapters |
| crates/cfx-ui-theme | Shared CFX graphical design and styling |
| crates/cfx-applet-core | Desktop-independent applet controls and provider registry |
| crates/cfx-applet-cosmic | Native COSMIC panel applet |
| tests/native | Native automated tests |
| packaging | Packaging and service definitions |
| assets | Presets, icons and branding |
| docs | Project documentation |

## Configuration

Unless XDG_CONFIG_HOME is overridden, configuration files are
stored beneath:

    ~/.config/cfx-audio/

Files include:

- settings.json — audio engine configuration
- presets.json — custom sound presets
- appearance.json — graphical preferences, motion, renderer and colour theme
- updates.json — update checking preferences

Back up these files before manually editing or removing them.

## Desktop applet development

The native COSMIC applet uses the same pinned libcosmic revision
as the main graphical application.

    cargo check -p cfx-applet-cosmic
    cargo test -p cfx-applet-core
    cargo build --release --locked -p cfx-applet-cosmic

See [APPLET_DEVELOPMENT.md](APPLET_DEVELOPMENT.md) for the
development installation procedure and architecture.

## Packaging

The common staging script assembles the native engine, CLI,
main GUI, COSMIC applet, service files, icons and documentation.

GitHub Actions includes DEB, RPM, Arch Linux and experimental
AppImage packaging jobs. A separate manually triggered ARM64 workflow builds and tests a native Debian package on an ARM64 runner.

See [PACKAGING.md](PACKAGING.md) for package-specific behaviour and [TESTING.md](TESTING.md) for manual regression coverage.

## Command-line interface

See [COMMAND_LINE_OPTIONS.md](COMMAND_LINE_OPTIONS.md).

## Acknowledgements

See [ACKNOWLEDGEMENTS.md](ACKNOWLEDGEMENTS.md).
