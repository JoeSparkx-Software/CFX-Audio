// SPDX-License-Identifier: AGPL-3.0-or-later

#pragma once

#include "DfxDsp.h"
#include "SpectrumWorker.h"

#include <cstddef>
#include <mutex>
#include <string>
#include <vector>
#include <utility>

namespace cosmic_audio_fx {

class CosmicAudioEngine final {
public:
    CosmicAudioEngine();
    ~CosmicAudioEngine() = default;

    CosmicAudioEngine(const CosmicAudioEngine&) = delete;
    CosmicAudioEngine& operator=(const CosmicAudioEngine&) = delete;

    static constexpr int SampleRate = 48000;
    static constexpr int Channels = 2;
    static constexpr int BitsPerSample = 16;

    enum class Effect {
        Fidelity = 0,
        Ambience = 1,
        Surround = 2,
        DynamicBoost = 3,
        Bass = 4
    };

    void setEnabled(bool enabled);
    bool isEnabled() const;

    void setMuted(bool muted);
    bool isMuted() const;

    bool setEffect(Effect effect, float value);
    float getEffect(Effect effect);

    struct EqualizerBand {
        int index;
        float frequency;
        float gain;
        float minFrequency;
        float maxFrequency;
    };

    struct EqualizerState {
        std::vector<EqualizerBand> bands;
        float balance;
        float masterGain;
        float filterQ;
        float volumeLeveling;
    };

    int equalizerBandCount();
    EqualizerState getEqualizerState();

    bool setEqualizerBandCount(int count);
    bool resetEqualizer();

    bool setEqualizerBandGains(
        const std::vector<std::pair<int, float>>& gains);

    bool setEqualizerBandFrequencies(
        const std::vector<std::pair<int, float>>& frequencies);

    bool setBalance(float value);
    bool setMasterGain(float value);
    bool setFilterQ(float value);
    bool setVolumeLeveling(float value);

    bool loadPreset(const std::wstring& path);
    DfxPreset getPresetInfo(const std::wstring& path);

    bool process(float* samples, std::size_t frames);

    SpectrumAnalyzer::Bands getSpectrum();


private:
    mutable std::mutex mutex_;
    DfxDsp dsp_;
    SpectrumWorker spectrum_;

    bool enabled_ = false;
    bool muted_ = false;
};

} // namespace cosmic_audio_fx
