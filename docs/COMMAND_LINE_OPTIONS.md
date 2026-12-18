# Cosmic Audio FX command-line interface

The native CLI communicates with the running Cosmic Audio FX
engine through its local Unix socket.

During development, the CLI executable is:

    ./build-native/cosmic-audio-fx

The graphical interface is a separate Rust application.

## Status and monitoring

    ./build-native/cosmic-audio-fx --status
    ./build-native/cosmic-audio-fx --spectrum
    ./build-native/cosmic-audio-fx --list-presets

## Enhancement control

    ./build-native/cosmic-audio-fx --power=1
    ./build-native/cosmic-audio-fx --power=0

## Presets

    ./build-native/cosmic-audio-fx --preset="Music"

## Audio effects

    ./build-native/cosmic-audio-fx --set_effect="bass:8,clarity:5"

Effect values range from 0 to 10.

Supported effect names and aliases:

- fidelity / clarity
- ambience
- surround
- dynamicboost / dynamic_boost
- bass / bassboost / bass_boost

## Equalizer

    ./build-native/cosmic-audio-fx --num_bands=15
    ./build-native/cosmic-audio-fx --reset_eq
    ./build-native/cosmic-audio-fx --set_band_gain="0:3,1:-2"
    ./build-native/cosmic-audio-fx --set_band_freq="0:25"

Supported equalizer band counts are 5, 10, 15, 20 and 31.

Band indices are zero-based.

Additional controls:

    ./build-native/cosmic-audio-fx --balance=0
    ./build-native/cosmic-audio-fx --master_gain=-3
    ./build-native/cosmic-audio-fx --filter_q=1.5
    ./build-native/cosmic-audio-fx --volume_leveling=2

## Help

    ./build-native/cosmic-audio-fx --help
