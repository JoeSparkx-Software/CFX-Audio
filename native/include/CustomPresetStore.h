// SPDX-License-Identifier: AGPL-3.0-or-later

#pragma once

#include "SettingsStore.h"

#include <filesystem>
#include <set>
#include <stdexcept>
#include <string>
#include <utility>

namespace cosmic_audio_fx {

class CustomPresetStore final {
public:
    using Json = nlohmann::json;

    explicit CustomPresetStore(
        std::filesystem::path path,
        std::set<std::string> factoryNames = {})
        : store_(std::move(path)),
          factoryNames_(std::move(factoryNames))
    {
        if (const auto loaded = store_.load()) {
            for (auto it = loaded->begin();
                 it != loaded->end(); ++it)
            {
                validateName(it.key());
                validateSound(it.value());
            }

            presets_ = *loaded;
        }
    }

    static std::filesystem::path defaultPath()
    {
        return SettingsStore::defaultPath()
            .parent_path() / "presets.json";
    }

    const Json& entries() const noexcept
    {
        return presets_;
    }

    bool contains(const std::string& name) const
    {
        return presets_.contains(name);
    }

    Json get(const std::string& name) const
    {
        requireExisting(name);
        return presets_.at(name);
    }

    void create(
        const std::string& name,
        const Json& snapshot)
    {
        validateName(name);

        if (contains(name))
            throw std::invalid_argument(
                "Preset already exists");

        auto next = presets_;
        next[name] = extractSound(snapshot);

        commit(std::move(next));
    }

    void update(
        const std::string& name,
        const Json& snapshot)
    {
        requireExisting(name);

        auto next = presets_;
        next[name] = extractSound(snapshot);

        commit(std::move(next));
    }

    void rename(
        const std::string& oldName,
        const std::string& newName)
    {
        requireExisting(oldName);
        validateName(newName);

        if (contains(newName))
            throw std::invalid_argument(
                "Preset already exists");

        auto next = presets_;

        auto sound = next.at(oldName);
        next.erase(oldName);
        next[newName] = std::move(sound);

        commit(std::move(next));
    }

    void remove(const std::string& name)
    {
        requireExisting(name);

        auto next = presets_;
        next.erase(name);

        commit(std::move(next));
    }

private:
    void validateName(const std::string& name) const
    {
        if (name.empty() ||
            name.size() > 80 ||
            name.front() == ' ' ||
            name.back() == ' ')
        {
            throw std::invalid_argument(
                "Invalid preset name");
        }

        for (const unsigned char character : name) {
            if (character < 32 ||
                character == 127 ||
                character == '/' ||
                character == '\\')
            {
                throw std::invalid_argument(
                    "Invalid character in preset name");
            }
        }

        if (factoryNames_.find(name) != factoryNames_.end())
            throw std::invalid_argument(
                "Factory presets cannot be modified");
    }

    void requireExisting(
        const std::string& name) const
    {
        validateName(name);

        if (!contains(name))
            throw std::invalid_argument(
                "Custom preset not found");
    }

    static void validateSound(const Json& sound)
    {
        if (!sound.is_object() ||
            sound.size() != 2 ||
            !sound.contains("effects") ||
            !sound.at("effects").is_object() ||
            !sound.contains("equalizer") ||
            !sound.at("equalizer").is_object())
        {
            throw std::invalid_argument(
                "Invalid custom preset data");
        }
    }

    static Json extractSound(const Json& snapshot)
    {
        Json sound = {
            {"effects", snapshot.at("effects")},
            {"equalizer", snapshot.at("equalizer")}
        };

        validateSound(sound);
        return sound;
    }

    void commit(Json next)
    {
        // Update memory only after the disk write succeeds.
        store_.save(next);
        presets_.swap(next);
    }

    SettingsStore store_;
    std::set<std::string> factoryNames_;
    Json presets_ = Json::object();
};

} // namespace cosmic_audio_fx
