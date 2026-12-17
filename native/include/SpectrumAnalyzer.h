// SPDX-License-Identifier: AGPL-3.0-or-later

#pragma once

#include <array>
#include <complex>
#include <cstddef>

namespace cosmic_audio_fx {

class SpectrumAnalyzer final {
public:
    static constexpr std::size_t FFTSize = 4096;
    static constexpr std::size_t BandCount = 128;
    static constexpr int SampleRate = 48000;

    static constexpr float MinFrequency = 20.0f;
    static constexpr float MaxFrequency = 20000.0f;

    using Samples = std::array<float, FFTSize>;
    using Bands = std::array<float, BandCount>;

    SpectrumAnalyzer();

    Bands analyze(
        const Samples& left,
        const Samples& right);

    static float bandFrequency(std::size_t index);

private:
    using Complex = std::complex<float>;

    std::array<float, FFTSize> window_{};
    std::array<Complex, FFTSize / 2> twiddles_{};
    std::array<std::size_t, FFTSize> reversed_{};

    std::array<Complex, FFTSize> work_{};
    std::array<float, FFTSize / 2 + 1> power_{};

    float windowSum_ = 0.0f;

    void transform(const Samples& samples);
};

} // namespace cosmic_audio_fx
