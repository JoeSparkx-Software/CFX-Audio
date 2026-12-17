// SPDX-License-Identifier: AGPL-3.0-or-later

#pragma once

#include "SpectrumAnalyzer.h"

#include <chrono>
#include <condition_variable>
#include <mutex>
#include <thread>

namespace cosmic_audio_fx {

class SpectrumWorker final {
public:
    SpectrumWorker();
    ~SpectrumWorker();

    SpectrumWorker(const SpectrumWorker&) = delete;
    SpectrumWorker& operator=(const SpectrumWorker&) = delete;

    // Called by the single audio processing thread.
    void push(const float* stereo, std::size_t frames);

    // Retrieve telemetry and renew the analysis lease.
    SpectrumAnalyzer::Bands snapshot();

private:
    using Clock = std::chrono::steady_clock;

    static constexpr std::size_t HopSize = 1536;

    SpectrumAnalyzer analyzer_;

    SpectrumAnalyzer::Samples left_{};
    SpectrumAnalyzer::Samples right_{};

    SpectrumAnalyzer::Bands bands_{};

    std::size_t writePosition_ = 0;
    std::size_t available_ = 0;
    std::size_t newFrames_ = 0;
    std::size_t generation_ = 0;

    Clock::time_point activeUntil_{};
    Clock::time_point lastAudio_{};
    Clock::time_point lastPublished_{};

    std::mutex mutex_;
    std::condition_variable wake_;

    bool stopping_ = false;

    // Accessed only by the audio producer.
    bool discontinuity_ = false;

    void clearLocked();
    void run();

    // Must be declared last.
    std::thread worker_;
};

} // namespace cosmic_audio_fx
