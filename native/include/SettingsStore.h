// SPDX-License-Identifier: AGPL-3.0-or-later

#pragma once

#include <filesystem>
#include <optional>
#include <nlohmann/json.hpp>

namespace cosmic_audio_fx {

class SettingsStore final {
public:
    static constexpr int Version = 1;

    explicit SettingsStore(std::filesystem::path path);

    static std::filesystem::path defaultPath();

    const std::filesystem::path& path() const noexcept;

    std::optional<nlohmann::json> load() const;

    void save(const nlohmann::json& settings) const;

private:
    std::filesystem::path path_;
};

} // namespace cosmic_audio_fx
