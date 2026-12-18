# Cosmic Audio FX development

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

    cargo run -p cosmic-audio-fx

The GUI connects to an existing engine or attempts to start its
configured user service.

## Manual engine testing

If the background service is already running, stop it before
launching a manual engine instance:

    systemctl --user stop cosmic-audio-fx.service

Start the engine:

    ./build-native/cafx_audio_runner --manual-route

Select Cosmic Audio FX in the system audio settings when ready
to test processing.

Press Ctrl+C to stop the manually launched engine.

The explicit manual routing argument overrides the saved
automatic routing preference.

## User service

After installing the development service, it can be managed with:

    systemctl --user start cosmic-audio-fx.service
    systemctl --user stop cosmic-audio-fx.service
    systemctl --user restart cosmic-audio-fx.service
    systemctl --user status cosmic-audio-fx.service

Inspect logs:

    journalctl --user -u cosmic-audio-fx.service -f

## Project structure

| Directory | Purpose |
| --- | --- |
| dsp | Upstream and adapted DSP implementation |
| audiopassthru | Supporting audio utility code |
| linux | Linux audio backend and native build system |
| native | CFX engine, IPC, tools and control implementation |
| crates/audio-core | Rust engine client and shared models |
| crates/cosmic-audio-fx | Graphical interface |
| tests/native | Native automated tests |
| packaging | Packaging and service definitions |
| assets | Presets, icons and branding |
| docs | Project documentation |

## Configuration

Unless XDG_CONFIG_HOME is overridden, configuration files are
stored beneath:

    ~/.config/cosmic-audio-fx/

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
