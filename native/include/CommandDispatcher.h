// SPDX-License-Identifier: AGPL-3.0-or-later

#pragma once

#include "CosmicAudioEngine.h"
#include "PresetCatalog.h"

#include <nlohmann/json.hpp>
#include <mutex>
#include <string>

namespace cosmic_audio_fx {

class CommandDispatcher final {
public:
    CommandDispatcher(
        CosmicAudioEngine& engine,
        const PresetCatalog& presets);

    nlohmann::json execute(
        const nlohmann::json& request);

private:
    nlohmann::json dispatch(
        const std::string& method,
        const nlohmann::json& params);

    nlohmann::json getStatus();

    CosmicAudioEngine& engine_;
    const PresetCatalog& presets_;

    std::mutex mutex_;
    std::string selectedPreset_;
    bool modified_ = false;
};

} // namespace cosmic_audio_fx
