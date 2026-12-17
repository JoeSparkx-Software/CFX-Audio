// SPDX-License-Identifier: AGPL-3.0-or-later

#include "SpectrumAnalyzer.h"

#include <algorithm>
#include <cmath>
#include <iostream>
#include <limits>
#include <stdexcept>

using cosmic_audio_fx::SpectrumAnalyzer;

namespace {

constexpr double Pi = 3.14159265358979323846;

int checks = 0;

void check(bool condition, const char* message)
{
    if (!condition)
        throw std::runtime_error(message);

    ++checks;

    std::cout << "[PASS] " << message << '\n';
}

SpectrumAnalyzer::Samples makeTone(
    float frequency,
    float amplitude)
{
    SpectrumAnalyzer::Samples samples{};

    for (std::size_t i = 0; i < samples.size(); ++i) {
        samples[i] = amplitude * static_cast<float>(
            std::sin(
                2.0 * Pi * frequency * i
                / SpectrumAnalyzer::SampleRate
            )
        );
    }

    return samples;
}

float peakFrequency(
    const SpectrumAnalyzer::Bands& bands)
{
    const auto peak = std::max_element(
        bands.begin(),
        bands.end()
    );

    return SpectrumAnalyzer::bandFrequency(
        static_cast<std::size_t>(
            peak - bands.begin()
        )
    );
}

float peakLevel(
    const SpectrumAnalyzer::Bands& bands)
{
    return *std::max_element(
        bands.begin(),
        bands.end()
    );
}

} // namespace

int main()
{
    try {
        SpectrumAnalyzer analyzer;

        SpectrumAnalyzer::Samples silence{};

        const auto silent =
            analyzer.analyze(silence, silence);

        check(
            silent.size() == 128,
            "128 spectrum display bands"
        );

        check(
            peakLevel(silent) == 0.0f,
            "Silence produces zero spectrum"
        );

        const auto bass = makeTone(100.0f, 0.5f);

        const auto bassBands =
            analyzer.analyze(bass, bass);

        const float bassPeak =
            peakFrequency(bassBands);

        std::cout << "Bass peak: "
                  << bassPeak << " Hz\n";

        check(
            bassPeak >= 75.0f
                && bassPeak <= 130.0f,
            "100 Hz bass tone correctly identified"
        );

        const auto mid = makeTone(1000.0f, 0.5f);

        const auto midBands =
            analyzer.analyze(mid, mid);

        const float midPeak =
            peakFrequency(midBands);

        std::cout << "Midrange peak: "
                  << midPeak << " Hz\n";

        check(
            midPeak >= 900.0f
                && midPeak <= 1100.0f,
            "1 kHz midrange tone correctly identified"
        );

        const auto treble =
            makeTone(10000.0f, 0.5f);

        const auto trebleBands =
            analyzer.analyze(treble, treble);

        const float treblePeak =
            peakFrequency(trebleBands);

        std::cout << "Treble peak: "
                  << treblePeak << " Hz\n";

        check(
            treblePeak >= 9000.0f
                && treblePeak <= 11000.0f,
            "10 kHz treble tone correctly identified"
        );

        const auto quiet =
            makeTone(1000.0f, 0.05f);

        const auto quietBands =
            analyzer.analyze(quiet, quiet);

        check(
            peakLevel(midBands)
                > peakLevel(quietBands),
            "Amplitude changes affect spectrum levels"
        );

        auto inverted = mid;

        for (auto& sample : inverted)
            sample = -sample;

        const auto antiphase =
            analyzer.analyze(mid, inverted);

        check(
            std::abs(
                peakLevel(antiphase)
                - peakLevel(midBands)
            ) < 0.0001f,
            "Stereo phase cancellation protection"
        );

        const auto singleChannel =
            analyzer.analyze(mid, silence);

        check(
            peakLevel(singleChannel) > 0.0f,
            "Single-channel audio remains visible"
        );

        auto invalid = silence;

        invalid[0] =
            std::numeric_limits<float>::quiet_NaN();

        invalid[1] =
            std::numeric_limits<float>::infinity();

        const auto sanitized =
            analyzer.analyze(invalid, invalid);

        check(
            peakLevel(sanitized) == 0.0f,
            "Invalid samples are sanitized"
        );

        check(
            std::all_of(
                midBands.begin(),
                midBands.end(),
                [](float value) {
                    return std::isfinite(value)
                        && value >= 0.0f
                        && value <= 1.0f;
                }
            ),
            "All spectrum values are finite and normalized"
        );

        check(
            peakLevel(
                analyzer.analyze(silence, silence)
            ) == 0.0f,
            "No residual spectrum after silence"
        );

        std::cout << "\n"
                  << checks
                  << " spectrum checks passed.\n";

        return 0;

    } catch (const std::exception& error) {
        std::cerr << "[FAIL] "
                  << error.what() << '\n';

        return 1;
    }
}
