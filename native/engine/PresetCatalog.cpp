// SPDX-License-Identifier: AGPL-3.0-or-later

#include "PresetCatalog.h"
#include "CosmicAudioEngine.h"

#include <algorithm>
#include <system_error>
#include <utility>

namespace cosmic_audio_fx {

bool PresetCatalog::scan(
    CosmicAudioEngine& engine,
    const std::filesystem::path& directory,
    bool factory)
{
    std::error_code error;

    if (!std::filesystem::is_directory(directory, error))
        return false;

    std::vector<PresetEntry> discovered;

    for (const auto& file :
         std::filesystem::directory_iterator(directory)) {

        if (!file.is_regular_file())
            continue;

        const auto extension = file.path().extension();

        if (extension != ".fac" && extension != ".usr")
            continue;

        const auto path =
            std::filesystem::absolute(file.path());

        const auto info =
            engine.getPresetInfo(path.wstring());

        if (info.name.empty())
            continue;

        const auto duplicate = std::find_if(
            discovered.begin(),
            discovered.end(),
            [&](const PresetEntry& entry) {
                return entry.name == info.name;
            });

        if (find(info.name) != nullptr ||
            duplicate != discovered.end())
        {
            continue;
        }

        discovered.push_back({
            info.name,
            path,
            factory
        });
    }

    if (discovered.empty())
        return false;

    for (auto& entry : discovered)
        entries_.push_back(std::move(entry));

    std::sort(
        entries_.begin(),
        entries_.end(),
        [](const PresetEntry& a, const PresetEntry& b) {
            return a.name < b.name;
        });

    return true;
}

const std::vector<PresetEntry>&
PresetCatalog::entries() const
{
    return entries_;
}

const PresetEntry* PresetCatalog::find(
    const std::wstring& name) const
{
    const auto result = std::find_if(
        entries_.begin(),
        entries_.end(),
        [&](const PresetEntry& entry) {
            return entry.name == name;
        });

    return result == entries_.end()
        ? nullptr
        : &(*result);
}

} // namespace cosmic_audio_fx
