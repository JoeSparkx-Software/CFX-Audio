// SPDX-License-Identifier: AGPL-3.0-or-later

#include "CosmicAudioEngine.h"
#include "float_convert.h"

#include <algorithm>
#include <array>
#include <cmath>
#include <stdexcept>
#include <type_traits>

namespace cosmic_audio_fx {

namespace {

constexpr std::size_t MaxBlockFrames = 1024;

bool validEffect(CosmicAudioEngine::Effect effect)
{
    const auto value = static_cast<int>(effect);
    return value >= 0 && value < 5;
}

} // namespace

CosmicAudioEngine::CosmicAudioEngine()
{
    if (dsp_.setSignalFormat(
            BitsPerSample,
            Channels,
            SampleRate,
            BitsPerSample) != 0)
    {
        throw std::runtime_error(
            "Failed to initialise DSP signal format");
    }

    dsp_.powerOn(false);
}

void CosmicAudioEngine::setEnabled(bool enabled)
{
    std::lock_guard<std::mutex> lock(mutex_);

    dsp_.powerOn(enabled);
    enabled_ = enabled;
}

bool CosmicAudioEngine::isEnabled() const
{
    std::lock_guard<std::mutex> lock(mutex_);
    return enabled_;
}

void CosmicAudioEngine::setMuted(bool muted)
{
    std::lock_guard<std::mutex> lock(mutex_);
    muted_ = muted;
}

bool CosmicAudioEngine::isMuted() const
{
    std::lock_guard<std::mutex> lock(mutex_);
    return muted_;
}

bool CosmicAudioEngine::setEffect(Effect effect, float value)
{
    if (!validEffect(effect) ||
        !std::isfinite(value) ||
        value < 0.0f ||
        value > 10.0f)
    {
        return false;
    }

    std::lock_guard<std::mutex> lock(mutex_);

    dsp_.setEffectValue(
        static_cast<DfxDsp::Effect>(effect),
        value);

    return true;
}

float CosmicAudioEngine::getEffect(Effect effect)
{
    if (!validEffect(effect))
        return -1.0f;

    std::lock_guard<std::mutex> lock(mutex_);

    return dsp_.getEffectValue(
        static_cast<DfxDsp::Effect>(effect)) * 10.0f;
}

int CosmicAudioEngine::equalizerBandCount()
{
    std::lock_guard<std::mutex> lock(mutex_);
    return dsp_.getNumEqBands();
}

CosmicAudioEngine::EqualizerState
CosmicAudioEngine::getEqualizerState()
{
    std::lock_guard<std::mutex> lock(mutex_);

    EqualizerState state{};

    const int count = dsp_.getNumEqBands();

    if (count < 1 || count > 31)
        throw std::runtime_error("Invalid EQ band count");

    state.bands.reserve(count);

    for (int i = 0; i < count; ++i) {
        EqualizerBand band{};

        band.index = i;
        band.frequency = dsp_.getEqBandFrequency(i);
        band.gain = dsp_.getEqBandBoostCut(i);

        dsp_.getEqBandFrequencyRange(
            i,
            &band.minFrequency,
            &band.maxFrequency);

        state.bands.push_back(band);
    }

    state.balance = dsp_.getBalance();
    state.masterGain = dsp_.getMasterGain();
    state.filterQ = dsp_.getFilterQ();
    state.volumeLeveling = dsp_.getVolumeLeveling();

    return state;
}

bool CosmicAudioEngine::resetEqualizer()
{
    std::lock_guard<std::mutex> lock(mutex_);

    const int count = dsp_.getNumEqBands();

    if (count != 5 && count != 10 && count != 15 &&
        count != 20 && count != 31)
    {
        return false;
    }

    return dsp_.resetEqualizerBands();
}

bool CosmicAudioEngine::setEqualizerBandCount(int count)
{
    switch (count) {
        case 5:
        case 10:
        case 15:
        case 20:
        case 31:
            break;

        default:
            return false;
    }

    std::lock_guard<std::mutex> lock(mutex_);

    dsp_.setNumBands(count);

    return dsp_.getNumEqBands() == count;
}

bool CosmicAudioEngine::setEqualizerBandGains(
    const std::vector<std::pair<int, float>>& gains)
{
    if (gains.empty())
        return false;

    std::lock_guard<std::mutex> lock(mutex_);

    const int count = dsp_.getNumEqBands();

    if (count < 1 || count > 31)
        return false;

    std::array<bool, 31> seen{};

    for (const auto& [index, gain] : gains) {
        if (index < 0 || index >= count ||
            !std::isfinite(gain) ||
            gain < -12.0f || gain > 12.0f)
        {
            return false;
        }

        if (seen[index])
            return false;

        seen[index] = true;
    }

    for (const auto& [index, gain] : gains)
        dsp_.setEqBandBoostCut(index, gain);

    return true;
}

bool CosmicAudioEngine::setEqualizerBandFrequencies(
    const std::vector<std::pair<int, float>>& frequencies)
{
    if (frequencies.empty())
        return false;

    std::lock_guard<std::mutex> lock(mutex_);

    const int count = dsp_.getNumEqBands();

    if (count < 1 || count > 31)
        return false;

    std::array<bool, 31> seen{};

    for (const auto& [index, frequency] : frequencies) {
        if (index < 0 || index >= count ||
            !std::isfinite(frequency))
        {
            return false;
        }

        if (seen[index])
            return false;

        seen[index] = true;

        float minimum = 0.0f;
        float maximum = 0.0f;

        dsp_.getEqBandFrequencyRange(
            index, &minimum, &maximum);

        if (!std::isfinite(minimum) ||
            !std::isfinite(maximum) ||
            minimum <= 0.0f ||
            maximum < minimum ||
            frequency < minimum ||
            frequency > maximum)
        {
            return false;
        }
    }

    for (const auto& [index, frequency] : frequencies)
        dsp_.setEqBandFrequency(index, frequency);

    return true;
}

bool CosmicAudioEngine::setBalance(float value)
{
    if (!std::isfinite(value) ||
        value < -20.0f || value > 20.0f)
        return false;

    std::lock_guard<std::mutex> lock(mutex_);
    dsp_.setBalance(std::round(value));

    return true;
}

bool CosmicAudioEngine::setMasterGain(float value)
{
    if (!std::isfinite(value) ||
        value < -20.0f || value > 20.0f)
        return false;

    std::lock_guard<std::mutex> lock(mutex_);
    dsp_.setMasterGain(std::round(value));

    return true;
}

bool CosmicAudioEngine::setFilterQ(float value)
{
    if (!std::isfinite(value) ||
        value < 1.0f || value > 3.0f)
        return false;

    std::lock_guard<std::mutex> lock(mutex_);
    dsp_.setFilterQ(std::round(value * 2.0f) / 2.0f);

    return true;
}

bool CosmicAudioEngine::setVolumeLeveling(float value)
{
    if (!std::isfinite(value) ||
        value < 0.0f || value > 4.0f)
        return false;

    std::lock_guard<std::mutex> lock(mutex_);
    dsp_.setVolumeLeveling(
        std::round(value * 2.0f) / 2.0f);

    return true;
}

bool CosmicAudioEngine::loadPreset(const std::wstring& path)
{
    if (path.empty())
        return false;

    std::lock_guard<std::mutex> lock(mutex_);

    const bool loaded = dsp_.loadPreset(path) == 0;

    dsp_.powerOn(enabled_);

    return loaded;
}

DfxPreset CosmicAudioEngine::getPresetInfo(
    const std::wstring& path)
{
    std::lock_guard<std::mutex> lock(mutex_);

    return dsp_.getPresetInfo(path);
}

SpectrumAnalyzer::Bands CosmicAudioEngine::getSpectrum()
{
    return spectrum_.snapshot();
}

bool CosmicAudioEngine::process(
    float* samples,
    std::size_t frames)
{
    if (frames == 0)
        return true;

    if (!samples || frames > MaxBlockFrames)
        return false;

    std::lock_guard<std::mutex> lock(mutex_);

    const auto count = frames * Channels;

    if (muted_) {
        std::fill_n(samples, count, 0.0f);
        spectrum_.push(samples, frames);
        return true;
    }

    // True DSP bypass: leave floating-point samples unchanged.
    if (!enabled_) {
        spectrum_.push(samples, frames);
        return true;
    }

    static_assert(std::is_same_v<int16_t, short>);

    std::array<short, MaxBlockFrames * Channels> pcm{};

    fxsound_linux::f32_to_s16_block(
        samples, pcm.data(), count);

    const int result = dsp_.processAudio(
        pcm.data(),
        pcm.data(),
        static_cast<int>(frames),
        0);

    // Preserve the original samples if DSP processing fails.
    if (result != 0) {
        spectrum_.push(samples, frames);
        return false;
    }

    fxsound_linux::s16_to_f32_block(
        pcm.data(), samples, count);

    spectrum_.push(samples, frames);

    return true;
}

} // namespace cosmic_audio_fx
