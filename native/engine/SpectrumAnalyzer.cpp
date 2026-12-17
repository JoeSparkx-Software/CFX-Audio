// SPDX-License-Identifier: AGPL-3.0-or-later

#include "SpectrumAnalyzer.h"

#include <algorithm>
#include <cmath>

namespace cosmic_audio_fx {

namespace {

constexpr double Pi = 3.14159265358979323846;
constexpr float NoiseFloorDb = -70.0f;

float sanitize(float value)
{
    if (!std::isfinite(value))
        return 0.0f;

    return std::clamp(value, -1.0f, 1.0f);
}

} // namespace

SpectrumAnalyzer::SpectrumAnalyzer()
{
    // Precompute the Hann window.
    for (std::size_t i = 0; i < FFTSize; ++i) {
        window_[i] = static_cast<float>(
            0.5 - 0.5 * std::cos(
                2.0 * Pi * i / (FFTSize - 1)
            )
        );

        windowSum_ += window_[i];
    }

    // Precompute FFT rotation factors.
    for (std::size_t i = 0; i < FFTSize / 2; ++i) {
        const double angle =
            -2.0 * Pi * i / FFTSize;

        twiddles_[i] = Complex(
            static_cast<float>(std::cos(angle)),
            static_cast<float>(std::sin(angle))
        );
    }

    // Precompute the bit-reversal lookup table.
    for (std::size_t i = 0; i < FFTSize; ++i) {
        std::size_t value = i;
        std::size_t reversed = 0;

        for (std::size_t n = FFTSize; n > 1; n >>= 1) {
            reversed =
                (reversed << 1) | (value & 1);

            value >>= 1;
        }

        reversed_[i] = reversed;
    }
}

void SpectrumAnalyzer::transform(
    const Samples& samples)
{
    for (std::size_t i = 0; i < FFTSize; ++i) {
        work_[reversed_[i]] = Complex(
            sanitize(samples[i]) * window_[i],
            0.0f
        );
    }

    // Iterative radix-2 Cooley-Tukey FFT.
    for (std::size_t length = 2;
         length <= FFTSize;
         length <<= 1)
    {
        const std::size_t half = length / 2;
        const std::size_t step = FFTSize / length;

        for (std::size_t offset = 0;
             offset < FFTSize;
             offset += length)
        {
            for (std::size_t j = 0; j < half; ++j) {
                const Complex even =
                    work_[offset + j];

                const Complex odd =
                    work_[offset + j + half]
                    * twiddles_[j * step];

                work_[offset + j] = even + odd;

                work_[offset + j + half] =
                    even - odd;
            }
        }
    }
}

float SpectrumAnalyzer::bandFrequency(
    std::size_t index)
{
    index = std::min(index, BandCount - 1);

    const double position =
        (static_cast<double>(index) + 0.5)
        / BandCount;

    return static_cast<float>(
        MinFrequency * std::pow(
            static_cast<double>(MaxFrequency)
                / MinFrequency,
            position
        )
    );
}

SpectrumAnalyzer::Bands SpectrumAnalyzer::analyze(
    const Samples& left,
    const Samples& right)
{
    // Analyse the left channel.
    transform(left);

    for (std::size_t i = 0; i < power_.size(); ++i)
        power_[i] = std::norm(work_[i]);

    // Combine with right-channel spectral power.
    transform(right);

    for (std::size_t i = 0; i < power_.size(); ++i) {
        power_[i] = 0.5f * (
            power_[i] + std::norm(work_[i])
        );
    }

    Bands result{};

    constexpr double binWidth =
        static_cast<double>(SampleRate) / FFTSize;

    const double ratio =
        static_cast<double>(MaxFrequency)
        / MinFrequency;

    const float amplitudeScale =
        2.0f / windowSum_;

    for (std::size_t band = 0;
         band < BandCount;
         ++band)
    {
        const double lower =
            MinFrequency * std::pow(
                ratio,
                static_cast<double>(band)
                    / BandCount
            );

        const double upper =
            MinFrequency * std::pow(
                ratio,
                static_cast<double>(band + 1)
                    / BandCount
            );

        const auto first = std::max<std::size_t>(
            1,
            static_cast<std::size_t>(
                std::ceil(lower / binWidth)
            )
        );

        const auto last = std::min<std::size_t>(
            FFTSize / 2 - 1,
            static_cast<std::size_t>(
                std::floor(upper / binWidth)
            )
        );

        float peakPower = 0.0f;

        if (first <= last) {
            // Use the strongest FFT bin in this band.
            for (std::size_t bin = first;
                 bin <= last;
                 ++bin)
            {
                peakPower = std::max(
                    peakPower,
                    power_[bin]
                );
            }
        } else {
            // Narrow bass bands may fall between bins.
            // Interpolate actual measured spectral power.
            const double position =
                bandFrequency(band) / binWidth;

            const auto a = std::min<std::size_t>(
                static_cast<std::size_t>(position),
                FFTSize / 2 - 1
            );

            const float fraction =
                static_cast<float>(position - a);

            peakPower =
                power_[a] * (1.0f - fraction)
                + power_[a + 1] * fraction;
        }

        const float amplitude =
            std::sqrt(std::max(0.0f, peakPower))
            * amplitudeScale;

        const float db = 20.0f * std::log10(
            std::max(amplitude, 1.0e-10f)
        );

        result[band] = std::clamp(
            (db - NoiseFloorDb) / -NoiseFloorDb,
            0.0f,
            1.0f
        );
    }

    return result;
}

} // namespace cosmic_audio_fx
