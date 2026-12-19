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

The development GUI selects OpenGL when every detected DRM card uses the legacy `radeon` kernel driver and no explicit `WGPU_BACKEND` was supplied. Unknown or mixed configurations keep wgpu's normal selection. This is a targeted workaround, not a general Vulkan capability probe.

To select OpenGL explicitly during development:

    WGPU_BACKEND=gl cargo run -p cfx-audio

For an installed release, use `WGPU_BACKEND=gl cfx-audio`. For Vulkan testing use `WGPU_BACKEND=vulkan`, provided it is supported on the test system.

When reporting X11 window icon problems, use `xprop WM_CLASS` and click the CFX Audio window. On the physical Mint 22.3 Cinnamon test machine, both fields were `cfx-audio`. The desktop launcher identifier and the X11 class are separate values.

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
| crates/cfx-audio | Graphical interface |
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
- appearance.json — graphical preferences
- updates.json — update checking preferences

Back up these files before manually editing or removing them.

## Command-line interface

See [COMMAND_LINE_OPTIONS.md](COMMAND_LINE_OPTIONS.md).

## Acknowledgements

See [ACKNOWLEDGEMENTS.md](ACKNOWLEDGEMENTS.md).
