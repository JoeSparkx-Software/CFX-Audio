#include "DfxDsp.h"

#include <cmath>
#include <cstdint>
#include <iostream>
#include <vector>

int main()
{
    constexpr int sample_rate = 48000;
    constexpr int channels = 2;
    constexpr int frames = 1024;

    DfxDsp dsp;

    const int format_result =
        dsp.setSignalFormat(16, channels, sample_rate, 16);

    std::cout << "Signal format result: "
              << format_result << '\n';

    std::cout << "EQ bands: "
              << dsp.getNumEqBands() << '\n';

    std::vector<short> input(frames * channels);
    std::vector<short> output(frames * channels);

    for (int i = 0; i < frames; ++i)
    {
        const auto sample = static_cast<short>(
            4000.0 * std::sin(
                2.0 * 3.141592653589793 *
                440.0 * i / sample_rate
            )
        );

        input[i * channels] = sample;
        input[i * channels + 1] = sample;
    }

    dsp.powerOn(true);
    dsp.setEffectValue(DfxDsp::Fidelity, 5.0f);

    const int process_result = dsp.processAudio(
        input.data(),
        output.data(),
        frames,
        0
    );

    std::cout << "Process result: "
              << process_result << '\n';

    std::size_t changed = 0;
    std::size_t nonzero = 0;

    for (std::size_t i = 0; i < output.size(); ++i)
    {
        if (input[i] != output[i])
            ++changed;

        if (output[i] != 0)
            ++nonzero;
    }

    std::cout << "Samples processed: " << output.size() << '\n';
    std::cout << "Changed samples: " << changed << '\n';
    std::cout << "Non-zero samples: " << nonzero << '\n';

    return nonzero == 0 ? 1 : 0;
}
