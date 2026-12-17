// SPDX-License-Identifier: AGPL-3.0-or-later

#include "SpectrumWorker.h"

#include <algorithm>

namespace cosmic_audio_fx {

using namespace std::chrono_literals;

SpectrumWorker::SpectrumWorker()
    : worker_(&SpectrumWorker::run, this)
{
}

SpectrumWorker::~SpectrumWorker()
{
    {
        std::lock_guard<std::mutex> lock(mutex_);
        stopping_ = true;
    }

    wake_.notify_one();

    if (worker_.joinable())
        worker_.join();
}

void SpectrumWorker::clearLocked()
{
    writePosition_ = 0;
    available_ = 0;
    newFrames_ = 0;

    bands_.fill(0.0f);

    lastAudio_ = {};
    lastPublished_ = {};

    ++generation_;
}

void SpectrumWorker::push(
    const float* stereo,
    std::size_t frames)
{
    if (!stereo || frames == 0)
        return;

    // Never wait for the visualizer on the audio thread.
    std::unique_lock<std::mutex> lock(
        mutex_, std::try_to_lock);

    if (!lock.owns_lock()) {
        discontinuity_ = true;
        return;
    }

    const auto now = Clock::now();

    if (now >= activeUntil_) {
        discontinuity_ = true;
        return;
    }

    // Do not analyse across missing audio blocks.
    if (discontinuity_
        || now - lastAudio_ > 250ms)
    {
        clearLocked();
        discontinuity_ = false;
    }

    for (std::size_t i = 0; i < frames; ++i) {
        left_[writePosition_] = stereo[i * 2];
        right_[writePosition_] = stereo[i * 2 + 1];

        writePosition_ =
            (writePosition_ + 1)
            % SpectrumAnalyzer::FFTSize;
    }

    available_ = std::min(
        available_ + frames,
        SpectrumAnalyzer::FFTSize
    );

    newFrames_ = std::min(
        newFrames_ + frames,
        SpectrumAnalyzer::FFTSize
    );

    lastAudio_ = now;
}

SpectrumAnalyzer::Bands SpectrumWorker::snapshot()
{
    std::lock_guard<std::mutex> lock(mutex_);

    const auto now = Clock::now();

    if (now >= activeUntil_)
        clearLocked();

    // Keep analysis active while a client is polling.
    activeUntil_ = now + 2s;

    wake_.notify_one();

    // Never return an indefinitely frozen spectrum.
    if (now - lastAudio_ > 250ms
        || now - lastPublished_ > 250ms)
    {
        return {};
    }

    return bands_;
}

void SpectrumWorker::run()
{
    SpectrumAnalyzer::Samples left{};
    SpectrumAnalyzer::Samples right{};

    std::unique_lock<std::mutex> lock(mutex_);

    while (!stopping_) {
        const auto now = Clock::now();

        if (now >= activeUntil_) {
            wake_.wait(lock, [this] {
                return stopping_
                    || Clock::now() < activeUntil_;
            });

            continue;
        }

        if (available_ < SpectrumAnalyzer::FFTSize
            || newFrames_ < HopSize)
        {
            wake_.wait_for(lock, 10ms);
            continue;
        }

        if (now - lastAudio_ > 250ms) {
            clearLocked();
            continue;
        }

        // Copy the rolling buffer in chronological order.
        for (std::size_t i = 0;
             i < SpectrumAnalyzer::FFTSize;
             ++i)
        {
            const auto index =
                (writePosition_ + i)
                % SpectrumAnalyzer::FFTSize;

            left[i] = left_[index];
            right[i] = right_[index];
        }

        const auto generation = generation_;

        newFrames_ = 0;

        // Release the mutex before performing the FFT.
        lock.unlock();

        const auto result =
            analyzer_.analyze(left, right);

        lock.lock();

        const auto completed = Clock::now();

        if (generation == generation_
            && completed < activeUntil_
            && completed - lastAudio_ <= 250ms)
        {
            bands_ = result;
            lastPublished_ = completed;
        }

        wake_.wait_for(lock, 32ms);
    }
}

} // namespace cosmic_audio_fx
