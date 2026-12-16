// SPDX-License-Identifier: AGPL-3.0-or-later

#include "CosmicAudioEngine.h"

#include <array>
#include <cmath>
#include <filesystem>
#include <iostream>
#include <limits>

using namespace cosmic_audio_fx;

int main(int argc, char** argv)
{
    if (argc != 2)
        return 1;

    CosmicAudioEngine engine;

    int failures = 0;

    auto check = [&](bool passed, const char* name) {
        std::cout << (passed ? "[PASS] " : "[FAIL] ")
                  << name << '\n';

        if (!passed)
            ++failures;
    };

    auto near = [](float a, float b) {
        return std::abs(a - b) < 0.15f;
    };

    const auto preset =
        std::filesystem::path(argv[1]).wstring();

    engine.setEnabled(true);

    constexpr std::array<int, 6> resolutions{
        5, 10, 15, 20, 31, 10
    };

    for (const int count : resolutions) {
        std::cout << "\nTesting " << count
                  << " EQ bands\n";

        check(engine.setEqualizerBandCount(count),
              "Change band count");

        check(engine.equalizerBandCount() == count,
              "Correct band count");

        check(engine.loadPreset(preset),
              "Load factory preset");

        const auto state = engine.getEqualizerState();

        check(state.bands.size() ==
                  static_cast<std::size_t>(count),
              "Preset preserves selected resolution");

        bool valid = true;
        float previous = 0.0f;

        for (const auto& band : state.bands) {
            valid = valid &&
                std::isfinite(band.frequency) &&
                std::isfinite(band.gain) &&
                band.frequency > previous &&
                band.frequency >= band.minFrequency &&
                band.frequency <= band.maxFrequency;

            previous = band.frequency;
        }

        check(valid, "Valid EQ frequency layout");

        check(engine.setEqualizerBandGains({
            {0, 3.0f},
            {count - 1, -2.0f}
        }), "Set multiple band gains");

        const auto updated = engine.getEqualizerState();

        check(near(updated.bands.front().gain, 3.0f),
              "First band gain updated");

        check(near(updated.bands.back().gain, -2.0f),
              "Last band gain updated");

        std::array<float, 2048> audio{};

        for (std::size_t i = 0; i < 1024; ++i) {
            const float sample =
                0.2f * std::sin(
                    6.2831853f * 440.0f *
                    static_cast<float>(i) / 48000.0f);

            audio[i * 2] = sample;
            audio[i * 2 + 1] = sample;
        }

        check(engine.process(audio.data(), 1024),
              "DSP processes audio after EQ change");

        bool finite = true;

        for (const float sample : audio)
            finite = finite && std::isfinite(sample);

        check(finite, "Processed samples remain finite");
    }

    std::cout << "\nTesting advanced controls\n";

    check(engine.setBalance(5.0f), "Set balance");
    check(engine.setMasterGain(-3.0f), "Set master gain");
    check(engine.setFilterQ(1.5f), "Set filter Q");
    check(engine.setVolumeLeveling(2.0f),
          "Set volume leveling");

    auto state = engine.getEqualizerState();

    check(near(state.balance, 5.0f), "Balance readback");
    check(near(state.masterGain, -3.0f),
          "Master gain readback");
    check(near(state.filterQ, 1.5f), "Filter Q readback");
    check(near(state.volumeLeveling, 2.0f),
          "Volume leveling readback");

    const auto band = state.bands.at(1);

    const float frequency = std::round(
        (band.minFrequency + band.maxFrequency) / 2.0f);

    check(engine.setEqualizerBandFrequencies({
        {1, frequency}
    }), "Set valid center frequency");

    state = engine.getEqualizerState();

    check(near(state.bands.at(1).frequency, frequency),
          "Center frequency readback");

    std::cout << "\nTesting invalid inputs\n";

    const float nan =
        std::numeric_limits<float>::quiet_NaN();

    const float previousGain =
        state.bands.front().gain;

    check(!engine.setEqualizerBandCount(7),
          "Reject unsupported band count");

    check(!engine.setEqualizerBandGains({{-1, 2.0f}}),
          "Reject negative band index");

    check(!engine.setEqualizerBandGains({{31, 2.0f}}),
          "Reject oversized band index");

    check(!engine.setEqualizerBandGains({{0, 13.0f}}),
          "Reject excessive gain");

    check(!engine.setEqualizerBandGains({{0, nan}}),
          "Reject NaN gain");

    check(!engine.setEqualizerBandGains({
        {0, 1.0f},
        {0, 2.0f}
    }), "Reject duplicate band indexes");

    check(!engine.setEqualizerBandGains({
        {0, 7.0f},
        {1, 99.0f}
    }), "Reject invalid batch");

    check(near(
        engine.getEqualizerState().bands.front().gain,
        previousGain),
        "Invalid batch preserves previous gain");

    check(!engine.setEqualizerBandFrequencies({
        {0, 99999.0f}
    }), "Reject invalid center frequency");

    check(!engine.setBalance(21.0f),
          "Reject invalid balance");

    check(!engine.setMasterGain(nan),
          "Reject NaN master gain");

    check(!engine.setFilterQ(0.5f),
          "Reject invalid filter Q");

    check(!engine.setVolumeLeveling(5.0f),
          "Reject invalid volume leveling");

    std::cout << "\nFailures: " << failures << '\n';

    return failures == 0 ? 0 : 2;
}
