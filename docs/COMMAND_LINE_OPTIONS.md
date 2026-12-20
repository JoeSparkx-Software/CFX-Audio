# CFX Audio command-line interface

The native CLI communicates with the running CFX Audio
engine through its local Unix socket.

During development, the CLI executable is:

    ./build-native/cfx-audio

The graphical interface is a separate Rust application named CFX Audio Control Centre (executable: `cfx-audio`).

After installation through a native package, the CLI is available as:

    cfx-audio-cli --status

The experimental AppImage provides CLI access through its entry point:

    ./CFX-Audio.AppImage --cli --status

Replace the example filename with the actual downloaded AppImage.

The AppImage can also launch its bundled engine through `--engine`.
Do not start a second manual engine while a CFX engine is active.
Portable lifecycle and clean-system compatibility remain experimental.

## Graphical application rendering

For graphical corruption on older hardware, close the GUI and launch it from a terminal with:

    LIBGL_ALWAYS_SOFTWARE=1 WGPU_BACKEND=gl cfx-audio

In Alpha 5, Automatic renderer mode uses software OpenGL on X11 and leaves normal renderer selection on Wayland. Change the saved preference under Settings → Appearance → Graphics renderer, then restart the Control Centre. The audio engine need not be restarted.

Use `WGPU_BACKEND=gl cfx-audio` to request OpenGL, or `WGPU_BACKEND=vulkan cfx-audio` on a supported system. Explicit `WGPU_BACKEND` takes precedence over the saved renderer preference; an existing `LIBGL_ALWAYS_SOFTWARE` value is preserved. The overrides are per-launch and affect graphical rendering, not DSP processing.

Software rendering may increase CPU usage; the spectrum visualizer did not render on the physical Mint 22.3 software OpenGL test and remains under investigation.

## Status and monitoring

    ./build-native/cfx-audio --status
    ./build-native/cfx-audio --spectrum
    ./build-native/cfx-audio --list-presets

## Enhancement control

    ./build-native/cfx-audio --power=1
    ./build-native/cfx-audio --power=0

## Presets

    ./build-native/cfx-audio --preset="Music"

## Audio effects

    ./build-native/cfx-audio --set_effect="bass:8,clarity:5"

Effect values range from 0 to 10.

Supported effect names and aliases:

- fidelity / clarity
- ambience
- surround
- dynamicboost / dynamic_boost
- bass / bassboost / bass_boost

## Equalizer

    ./build-native/cfx-audio --num_bands=15
    ./build-native/cfx-audio --reset_eq
    ./build-native/cfx-audio --set_band_gain="0:3,1:-2"
    ./build-native/cfx-audio --set_band_freq="0:25"

Supported equalizer band counts are 5, 10, 15, 20 and 31.

Band indices are zero-based.

Additional controls:

    ./build-native/cfx-audio --balance=0
    ./build-native/cfx-audio --master_gain=-3
    ./build-native/cfx-audio --filter_q=1.5
    ./build-native/cfx-audio --volume_leveling=2

## Help

    ./build-native/cfx-audio --help
