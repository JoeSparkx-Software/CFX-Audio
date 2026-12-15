// SPDX-License-Identifier: AGPL-3.0-or-later

#include "CosmicAudioEngine.h"

#include <algorithm>
#include <cmath>
#include <cstring>
#include <filesystem>
#include <iostream>
#include <limits>
#include <vector>

using cosmic_audio_fx::CosmicAudioEngine;

namespace {

int failures = 0;

void check(bool passed, const char* description)
{
    std::cout << (passed ? "[PASS] " : "[FAIL] ")
              << description << '\n';

    if (!passed)
        ++failures;
}

} // namespace

int main(int argc, char** argv)
{
    try {
        CosmicAudioEngine engine;

        constexpr std::size_t frames = 1024;
        constexpr std::size_t channels = 2;

        std::vector<float> input(frames * channels);

        for (std::size_t i = 0; i < frames; ++i) {
            const float sample = 0.12f * std::sin(
                2.0 * 3.141592653589793 *
                440.0 * i / 48000.0);

            input[i * channels] = sample;
            input[i * channels + 1] = sample;
        }

        auto buffer = input;

        check(!engine.isEnabled(),
              "Engine defaults to bypass");

        check(!engine.isMuted(),
              "Engine defaults to unmuted");

        check(engine.equalizerBandCount() == 31,
              "31-band equalizer available");

        // Bypass must preserve every sample exactly.
        check(engine.process(buffer.data(), frames),
              "Bypass processing succeeds");

        check(std::memcmp(
                  buffer.data(),
                  input.data(),
                  input.size() * sizeof(float)) == 0,
              "Bypass is bit-exact");

        // Mute must produce silence.
        engine.setMuted(true);

        check(engine.isMuted(), "Mute state enabled");

        check(engine.process(buffer.data(), frames),
              "Muted processing succeeds");

        check(std::all_of(
                  buffer.begin(), buffer.end(),
                  [](float s) { return s == 0.0f; }),
              "Mute produces complete silence");

        engine.setMuted(false);

        // Verify all five effects round-trip.
        const char* names[] = {
            "Fidelity",
            "Ambience",
            "Surround",
            "Dynamic Boost",
            "Bass"
        };

        for (int i = 0; i < 5; ++i) {
            const auto effect =
                static_cast<CosmicAudioEngine::Effect>(i);

            const bool accepted =
                engine.setEffect(effect, 5.0f);

            const float value = engine.getEffect(effect);

            check(accepted && std::abs(value - 5.0f) < 0.001f,
                  names[i]);
        }

        using Effect = CosmicAudioEngine::Effect;

        check(!engine.setEffect(Effect::Bass, -1.0f),
              "Reject negative effect values");

        check(!engine.setEffect(Effect::Bass, 11.0f),
              "Reject effect values above 10");

        check(!engine.setEffect(
                  Effect::Bass,
                  std::numeric_limits<float>::quiet_NaN()),
              "Reject NaN effect values");

        check(!engine.setEffect(
                  Effect::Bass,
                  std::numeric_limits<float>::infinity()),
              "Reject infinite effect values");

        check(!engine.setEffect(
                  static_cast<Effect>(99), 5.0f),
              "Reject invalid effect identifiers");

        // Validate enhancement.
        engine.setEnabled(true);

        check(engine.isEnabled(),
              "Enhancement enabled");

        buffer = input;

        check(engine.process(buffer.data(), frames),
              "Enhanced audio processing succeeds");

        check(buffer != input,
              "Enhancement modifies audio samples");

        check(std::all_of(
                  buffer.begin(), buffer.end(),
                  [](float s) { return std::isfinite(s); }),
              "Enhanced samples are finite");

        check(std::any_of(
                  buffer.begin(), buffer.end(),
                  [](float s) { return s != 0.0f; }),
              "Enhanced audio is non-silent");

        // Validate processing arguments.
        check(engine.process(nullptr, 0),
              "Zero-frame processing accepted");

        check(!engine.process(nullptr, frames),
              "Reject null audio buffer");

        check(!engine.process(buffer.data(), 1025),
              "Reject oversized audio block");

        // Factory preset.
        if (argc > 1) {
            const auto path = std::filesystem::path(argv[1]);

            check(engine.loadPreset(path.wstring()),
                  "Factory preset loads successfully");

            check(engine.isEnabled(),
                  "Preset load preserves enhancement state");

            buffer = input;

            check(engine.process(buffer.data(), frames),
                  "Processing succeeds after preset load");
        } else {
            check(false, "Factory preset path supplied");
        }

        // Return to bypass.
        engine.setEnabled(false);
        buffer = input;

        check(engine.process(buffer.data(), frames),
              "Return to bypass succeeds");

        check(buffer == input,
              "Bypass restored after enhancement");

    } catch (const std::exception& e) {
        std::cerr << "[ERROR] " << e.what() << '\n';
        return 1;
    }

    std::cout << "\nFailures: " << failures << '\n';

    return failures == 0 ? 0 : 1;
}
