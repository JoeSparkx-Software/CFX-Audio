// SPDX-License-Identifier: AGPL-3.0-or-later

#pragma once

#include "CosmicAudioEngine.h"
#include "PresetCatalog.h"
#include "CustomPresetStore.h"
#include <optional>

#include <nlohmann/json.hpp>
#include <functional>
#include <mutex>
#include <string>

namespace cosmic_audio_fx {

class CommandDispatcher final {
public:
    using DeviceProvider = std::function<nlohmann::json()>;
    using DeviceSelector = std::function<bool(const std::string&)>;

    CommandDispatcher(
        CosmicAudioEngine& engine,
        const PresetCatalog& presets,
        DeviceProvider devices = {},
        DeviceSelector selectDevice = {});

    nlohmann::json execute(
        const nlohmann::json& request);

    void loadCustomPresets(const std::filesystem::path& path);

    nlohmann::json snapshotSettings();
    void restoreSettings(const nlohmann::json& settings);

private:
    nlohmann::json dispatch(
        const std::string& method,
        const nlohmann::json& params);

    nlohmann::json getStatus();
    void applySettings(const nlohmann::json& settings);
    void applySettingsWithRollback(
        const nlohmann::json& settings);

    CosmicAudioEngine& engine_;
    const PresetCatalog& presets_;
    std::optional<CustomPresetStore> customPresets_;
    DeviceProvider devices_;
    DeviceSelector selectDevice_;

    std::mutex mutex_;
    std::string selectedPreset_;
    bool modified_ = false;
    bool autoRoute_ = false;
};

} // namespace cosmic_audio_fx
