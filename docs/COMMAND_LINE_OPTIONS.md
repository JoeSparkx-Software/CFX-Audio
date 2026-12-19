# CFX Audio command-line interface

The native CLI communicates with the running CFX Audio
engine through its local Unix socket.

During development, the CLI executable is:

    ./build-native/cfx-audio

The graphical interface is a separate Rust application.

## Graphical application rendering

For graphical corruption on older hardware, close the GUI and launch it from a terminal with:

    WGPU_BACKEND=gl cfx-audio

This selects OpenGL for the graphical application only. It does not change the audio engine or permanently set the environment variable.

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
