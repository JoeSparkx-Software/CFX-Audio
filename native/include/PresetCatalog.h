// SPDX-License-Identifier: AGPL-3.0-or-later

#pragma once

#include <filesystem>
#include <string>
#include <vector>

namespace cosmic_audio_fx {

class CosmicAudioEngine;

struct PresetEntry {
    std::wstring name;
    std::filesystem::path path;
    bool factory = false;
};

class PresetCatalog final {
public:
    bool scan(
        CosmicAudioEngine& engine,
        const std::filesystem::path& directory,
        bool factory);

    const std::vector<PresetEntry>& entries() const;

    const PresetEntry* find(
        const std::wstring& name) const;

private:
    std::vector<PresetEntry> entries_;
};

} // namespace cosmic_audio_fx
