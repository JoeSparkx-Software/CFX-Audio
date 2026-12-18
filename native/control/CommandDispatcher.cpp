// SPDX-License-Identifier: AGPL-3.0-or-later

#include "CommandDispatcher.h"

#include <array>
#include <cmath>
#include <charconv>
#include <cuchar>
#include <climits>
#include <locale.h>
#include <map>
#include <stdexcept>
#include <utility>
#include <vector>

namespace cosmic_audio_fx {

using Json = nlohmann::json;
using Effect = CosmicAudioEngine::Effect;

namespace {

const std::array<std::pair<const char*, Effect>, 5>
    effectNames{{
        {"fidelity", Effect::Fidelity},
        {"ambience", Effect::Ambience},
        {"surround", Effect::Surround},
        {"dynamicboost", Effect::DynamicBoost},
        {"bass", Effect::Bass}
    }};

const std::map<std::string, Effect> effectAliases{
    {"fidelity", Effect::Fidelity},
    {"clarity", Effect::Fidelity},
    {"ambience", Effect::Ambience},
    {"surround", Effect::Surround},
    {"dynamicboost", Effect::DynamicBoost},
    {"dynamic_boost", Effect::DynamicBoost},
    {"bass", Effect::Bass},
    {"bassboost", Effect::Bass},
    {"bass_boost", Effect::Bass}
};

class Utf8LocaleGuard final {
public:
    Utf8LocaleGuard()
    {
        locale_ = newlocale(
            LC_CTYPE_MASK, "C.UTF-8", nullptr);

        if (!locale_)
            throw std::runtime_error(
                "Unable to create UTF-8 locale");

        previous_ = uselocale(locale_);

        if (!previous_) {
            freelocale(locale_);

            throw std::runtime_error(
                "Unable to activate UTF-8 locale");
        }
    }

    ~Utf8LocaleGuard()
    {
        uselocale(previous_);
        freelocale(locale_);
    }

    Utf8LocaleGuard(const Utf8LocaleGuard&) = delete;
    Utf8LocaleGuard& operator=(
        const Utf8LocaleGuard&) = delete;

private:
    locale_t locale_ = nullptr;
    locale_t previous_ = nullptr;
};

std::string toUtf8(const std::wstring& value)
{
    static_assert(sizeof(wchar_t) == 4);

    Utf8LocaleGuard locale;
    std::mbstate_t state{};
    std::string result;

    for (const wchar_t character : value) {
        const auto codepoint =
            static_cast<char32_t>(character);

        if (codepoint > 0x10FFFF ||
            (codepoint >= 0xD800 &&
             codepoint <= 0xDFFF))
        {
            throw std::invalid_argument(
                "Invalid Unicode codepoint");
        }

        char buffer[MB_LEN_MAX];

        const auto count = std::c32rtomb(
            buffer, codepoint, &state);

        if (count == static_cast<std::size_t>(-1))
            throw std::invalid_argument(
                "Invalid Unicode character");

        result.append(buffer, count);
    }

    return result;
}

std::wstring fromUtf8(const std::string& value)
{
    static_assert(sizeof(wchar_t) == 4);

    Utf8LocaleGuard locale;
    std::mbstate_t state{};
    std::wstring result;

    std::size_t offset = 0;

    while (offset < value.size()) {
        char32_t character = 0;

        const auto count = std::mbrtoc32(
            &character,
            value.data() + offset,
            value.size() - offset,
            &state);

        if (count == static_cast<std::size_t>(-1) ||
            count == static_cast<std::size_t>(-2) ||
            count == static_cast<std::size_t>(-3))
        {
            throw std::invalid_argument(
                "Invalid UTF-8 string");
        }

        if (character > 0x10FFFF ||
            (character >= 0xD800 &&
             character <= 0xDFFF))
        {
            throw std::invalid_argument(
                "Invalid Unicode codepoint");
        }

        result.push_back(
            static_cast<wchar_t>(character));

        offset += count == 0 ? 1 : count;
    }

    return result;
}

} // namespace

CommandDispatcher::CommandDispatcher(
    CosmicAudioEngine& engine,
    const PresetCatalog& presets,
    DeviceProvider devices,
    DeviceSelector selectDevice)
    : engine_(engine),
      presets_(presets),
      devices_(std::move(devices)),
      selectDevice_(std::move(selectDevice))
{
}

void CommandDispatcher::loadCustomPresets(
    const std::filesystem::path& path)
{
    std::lock_guard<std::mutex> lock(mutex_);

    std::set<std::string> factoryNames;

    for (const auto& preset : presets_.entries())
        factoryNames.insert(toUtf8(preset.name));

    customPresets_.emplace(
        path, std::move(factoryNames));
}

Json CommandDispatcher::execute(const Json& request)
{
    std::lock_guard<std::mutex> lock(mutex_);

    Json id = nullptr;

    try {
        if (!request.is_object())
            throw std::invalid_argument(
                "Request must be an object");

        if (request.contains("id"))
            id = request.at("id");

        const auto method =
            request.at("method").get<std::string>();

        const auto params =
            request.value("params", Json::object());

        if (!params.is_object())
            throw std::invalid_argument(
                "Params must be an object");

        return {
            {"id", id},
            {"result", dispatch(method, params)}
        };

    } catch (const std::exception& error) {
        return {
            {"id", id},
            {"error", {
                {"message", error.what()}
            }}
        };
    }
}

Json CommandDispatcher::dispatch(
    const std::string& method,
    const Json& params)
{
    if (method == "status.get")
        return getStatus();

    if (method == "device.list") {
        if (!devices_)
            throw std::runtime_error(
                "Audio device backend unavailable");

        return devices_();
    }

    if (method == "device.set") {
        if (!selectDevice_)
            throw std::runtime_error(
                "Audio device backend unavailable");

        const auto id = params.at("id").get<std::string>();

        if (id.empty() || id == "cosmic_audio_fx")
            throw std::invalid_argument("Invalid output device");

        if (!selectDevice_(id))
            throw std::runtime_error(
                "Unable to activate output device: " + id);

        return {
            {"success", true},
            {"selected", id}
        };
    }

    if (method == "routing.auto.set") {
        const auto& enabled = params.at("enabled");

        if (!enabled.is_boolean())
            throw std::invalid_argument(
                "Automatic routing must be boolean");

        autoRoute_ = enabled.get<bool>();

        return {
            {"success", true},
            {"auto_route", autoRoute_}
        };
    }

    if (method == "power.set") {
        const bool enabled =
            params.at("enabled").get<bool>();

        engine_.setEnabled(enabled);

        return {
            {"success", true},
            {"power", engine_.isEnabled()}
        };
    }

    if (method == "spectrum.get") {
        const auto bands = engine_.getSpectrum();

        return {
            {"sample_rate", SpectrumAnalyzer::SampleRate},
            {"fft_size", SpectrumAnalyzer::FFTSize},
            {"band_count", SpectrumAnalyzer::BandCount},
            {"min_frequency", SpectrumAnalyzer::MinFrequency},
            {"max_frequency", SpectrumAnalyzer::MaxFrequency},
            {"bands", bands}
        };
    }

    if (method == "preset.list") {
        Json list = Json::array();

        for (const auto& preset : presets_.entries()) {
            list.push_back({
                {"name", toUtf8(preset.name)},
                {"factory", preset.factory}
            });
        }

        if (customPresets_) {
            const auto& custom = customPresets_->entries();

            for (auto it = custom.begin();
                 it != custom.end(); ++it)
            {
                list.push_back({
                    {"name", it.key()},
                    {"factory", false}
                });
            }
        }

        return list;
    }

    if (method == "preset.create" ||
        method == "preset.update" ||
        method == "preset.rename" ||
        method == "preset.delete")
    {
        if (!customPresets_)
            throw std::runtime_error(
                "Custom preset storage unavailable");

        const auto name =
            params.at("name").get<std::string>();

        if (method == "preset.create" ||
            method == "preset.update")
        {
            if (!engine_.isEnabled())
                throw std::runtime_error(
                    "Enhancement must be enabled");

            const auto sound = getStatus();

            if (method == "preset.create")
                customPresets_->create(name, sound);
            else
                customPresets_->update(name, sound);

            selectedPreset_ = name;
            modified_ = false;
        }
        else if (method == "preset.rename") {
            const auto newName =
                params.at("new_name").get<std::string>();

            customPresets_->rename(name, newName);

            if (selectedPreset_ == name)
                selectedPreset_ = newName;
        }
        else {
            customPresets_->remove(name);

            if (selectedPreset_ == name) {
                selectedPreset_.clear();
                modified_ = true;
            }
        }

        return {
            {"success", true},
            {"preset", selectedPreset_.empty()
                ? Json(nullptr)
                : Json(selectedPreset_)}
        };
    }

    if (method == "preset.set") {
        const auto name =
            params.at("name").get<std::string>();

        if (!engine_.isEnabled())
            throw std::runtime_error(
                "Enhancement must be enabled");

        if (customPresets_ &&
            customPresets_->contains(name))
        {
            const auto sound =
                customPresets_->get(name);

            auto settings = getStatus();

            settings["effects"] = sound.at("effects");
            settings["equalizer"] = sound.at("equalizer");
            settings["preset"] = name;
            settings["modified"] = false;

            applySettingsWithRollback(settings);

            return {
                {"success", true},
                {"preset", selectedPreset_}
            };
        }

        const auto* preset =
            presets_.find(fromUtf8(name));

        if (!preset)
            throw std::invalid_argument(
                "Unknown preset: " + name);

        if (!engine_.loadPreset(
                preset->path.wstring()))
        {
            throw std::runtime_error(
                "Preset loading failed");
        }

        selectedPreset_ = name;
        modified_ = false;

        return {
            {"success", true},
            {"preset", selectedPreset_}
        };
    }

    if (method == "effects.set") {
        const auto& values = params.at("effects");

        if (!values.is_object() || values.empty())
            throw std::invalid_argument(
                "Expected effect values");

        std::vector<std::pair<Effect, float>> changes;

        // Validate the entire request before applying it.
        for (auto it = values.begin();
             it != values.end(); ++it)
        {
            const auto alias =
                effectAliases.find(it.key());

            if (alias == effectAliases.end())
                throw std::invalid_argument(
                    "Unknown effect: " + it.key());

            const float value = it.value().get<float>();

            if (!std::isfinite(value) ||
                value < 0.0f || value > 10.0f)
            {
                throw std::invalid_argument(
                    "Effect value outside 0-10 range");
            }

            for (const auto& change : changes) {
                if (change.first == alias->second)
                    throw std::invalid_argument(
                        "Duplicate effect alias");
            }

            changes.emplace_back(alias->second, value);
        }

        for (const auto& change : changes) {
            if (!engine_.setEffect(
                    change.first, change.second))
            {
                throw std::runtime_error(
                    "Effect update failed");
            }
        }

        modified_ = true;

        return {
            {"success", true},
            {"modified", modified_}
        };
    }

    if (method == "eq.reset") {
        if (!engine_.resetEqualizer())
            throw std::runtime_error(
                "Equalizer reset failed");

        modified_ = true;

        return {
            {"success", true},
            {"modified", modified_},
            {"num_bands", engine_.equalizerBandCount()}
        };
    }

    if (method == "eq.count.set") {
        const auto& value = params.at("count");

        if (!value.is_number_integer() ||
            value < 5 || value > 31)
        {
            throw std::invalid_argument(
                "Invalid EQ band count");
        }

        if (!engine_.setEqualizerBandCount(
                value.get<int>()))
        {
            throw std::invalid_argument(
                "Supported band counts: 5, 10, 15, 20, 31");
        }

        modified_ = true;

        return {
            {"success", true},
            {"modified", modified_},
            {"num_bands", engine_.equalizerBandCount()}
        };
    }

    if (method == "eq.gains.set" ||
        method == "eq.frequencies.set")
    {
        const auto& bands = params.at("bands");

        if (!bands.is_object() ||
            bands.empty() ||
            bands.size() > 31)
        {
            throw std::invalid_argument(
                "Expected EQ band values");
        }

        std::vector<std::pair<int, float>> changes;

        for (auto it = bands.begin();
             it != bands.end(); ++it)
        {
            const auto& key = it.key();

            int index = -1;

            const auto parsed = std::from_chars(
                key.data(),
                key.data() + key.size(),
                index);

            if (parsed.ec != std::errc{} ||
                parsed.ptr != key.data() + key.size() ||
                index < 0 || index >= 31)
            {
                throw std::invalid_argument(
                    "Invalid band index: " + key);
            }

            if (!it.value().is_number())
                throw std::invalid_argument(
                    "Band value must be numeric");

            const float value = it.value().get<float>();

            if (!std::isfinite(value))
                throw std::invalid_argument(
                    "Band value must be finite");

            changes.emplace_back(index, value);
        }

        const bool success =
            method == "eq.gains.set"
                ? engine_.setEqualizerBandGains(changes)
                : engine_.setEqualizerBandFrequencies(
                    changes);

        if (!success)
            throw std::invalid_argument(
                "Invalid equalizer band update");

        modified_ = true;

        return {
            {"success", true},
            {"modified", modified_}
        };
    }

    if (method == "eq.balance.set" ||
        method == "eq.master_gain.set" ||
        method == "eq.filter_q.set" ||
        method == "eq.volume_leveling.set")
    {
        const auto& input = params.at("value");

        if (!input.is_number())
            throw std::invalid_argument(
                "Expected numeric value");

        const float value = input.get<float>();

        bool success = false;

        if (method == "eq.balance.set")
            success = engine_.setBalance(value);

        else if (method == "eq.master_gain.set")
            success = engine_.setMasterGain(value);

        else if (method == "eq.filter_q.set")
            success = engine_.setFilterQ(value);

        else if (method == "eq.volume_leveling.set")
            success = engine_.setVolumeLeveling(value);

        if (!success)
            throw std::invalid_argument(
                "Equalizer setting outside permitted range");

        modified_ = true;

        const auto state = engine_.getEqualizerState();

        float applied = 0.0f;

        if (method == "eq.balance.set")
            applied = state.balance;

        else if (method == "eq.master_gain.set")
            applied = state.masterGain;

        else if (method == "eq.filter_q.set")
            applied = state.filterQ;

        else if (method == "eq.volume_leveling.set")
            applied = state.volumeLeveling;

        return {
            {"success", true},
            {"modified", modified_},
            {"value", applied}
        };
    }

    throw std::invalid_argument(
        "Unknown method: " + method);
}


Json CommandDispatcher::snapshotSettings()
{
    std::lock_guard<std::mutex> lock(mutex_);

    auto settings = getStatus();

    settings.erase("running");
    settings.erase("muted");

    return settings;
}

void CommandDispatcher::restoreSettings(const Json& settings)
{
    std::lock_guard<std::mutex> lock(mutex_);

    applySettingsWithRollback(settings);
}

void CommandDispatcher::applySettingsWithRollback(
    const Json& settings)
{
    const auto previous = getStatus();

    try {
        applySettings(settings);
    } catch (...) {
        try {
            applySettings(previous);
        } catch (...) {
            throw std::runtime_error(
                "Settings restoration and rollback failed");
        }

        throw;
    }
}

void CommandDispatcher::applySettings(const Json& settings)
{
    const bool power =
        settings.at("power").get<bool>();

    const bool modified =
        settings.at("modified").get<bool>();

    const bool autoRoute =
        settings.value("auto_route", false);

    const auto& preset =
        settings.at("preset");

    const auto& eq =
        settings.at("equalizer");

    const auto& effects =
        settings.at("effects");

    if (!preset.is_null() && !preset.is_string())
        throw std::invalid_argument("Invalid saved preset");

    if (!effects.is_object() ||
        effects.size() != effectNames.size())
        throw std::invalid_argument("Invalid saved effects");

    for (const auto& effect : effectNames) {
        if (!effects.contains(effect.first))
            throw std::invalid_argument("Missing saved effect");
    }

    const auto& countValue = eq.at("num_bands");

    if (!countValue.is_number_integer())
        throw std::invalid_argument("Invalid saved EQ count");

    const int count = countValue.get<int>();

    if (count != 5 && count != 10 && count != 15 &&
        count != 20 && count != 31)
        throw std::invalid_argument("Invalid saved EQ count");

    const auto& bands = eq.at("bands");

    if (!bands.is_array() ||
        bands.size() != static_cast<std::size_t>(count))
        throw std::invalid_argument("Invalid saved EQ bands");

    Json frequencies = Json::object();
    Json gains = Json::object();

    for (const auto& band : bands) {
        const auto& indexValue = band.at("index");

        if (!indexValue.is_number_integer())
            throw std::invalid_argument("Invalid saved EQ index");

        const int index = indexValue.get<int>();

        if (index < 0 || index >= count)
            throw std::invalid_argument("Invalid saved EQ index");

        const auto key = std::to_string(index);

        if (frequencies.contains(key))
            throw std::invalid_argument("Duplicate saved EQ band");

        frequencies[key] = band.at("frequency");
        gains[key] = band.at("gain");
    }

    // Preset loading requires enhancement to be enabled.
    // Restore the saved power state after applying all controls.
    engine_.setEnabled(true);

    bool missingPreset = false;

    if (preset.is_null()) {
        selectedPreset_.clear();
    } else {
        const auto name = preset.get<std::string>();

        if (const auto* factory =
                presets_.find(fromUtf8(name)))
        {
            if (!engine_.loadPreset(
                    factory->path.wstring()))
            {
                throw std::runtime_error(
                    "Preset loading failed");
            }

            selectedPreset_ = name;
        }
        else if (customPresets_ &&
                 customPresets_->contains(name))
        {
            selectedPreset_ = name;
        }
        else {
            // Keep saved sound values even if the named
            // preset was renamed, removed or unavailable.
            selectedPreset_.clear();
            missingPreset = true;
        }
    }

    dispatch("effects.set", {
        {"effects", effects}
    });

    dispatch("eq.count.set", {
        {"count", count}
    });

    dispatch("eq.frequencies.set", {
        {"bands", frequencies}
    });

    dispatch("eq.gains.set", {
        {"bands", gains}
    });

    dispatch("eq.balance.set", {
        {"value", eq.at("balance")}
    });

    dispatch("eq.master_gain.set", {
        {"value", eq.at("master_gain")}
    });

    dispatch("eq.filter_q.set", {
        {"value", eq.at("filter_q")}
    });

    dispatch("eq.volume_leveling.set", {
        {"value", eq.at("volume_leveling")}
    });

    modified_ = modified || missingPreset;
    autoRoute_ = autoRoute;

    engine_.setEnabled(power);
}

Json CommandDispatcher::getStatus()
{
    Json effects = Json::object();

    for (const auto& item : effectNames) {
        effects[item.first] =
            engine_.getEffect(item.second);
    }

    const auto eq = engine_.getEqualizerState();

    Json bands = Json::array();

    for (const auto& band : eq.bands) {
        bands.push_back({
            {"index", band.index},
            {"frequency", band.frequency},
            {"gain", band.gain},
            {"min_frequency", band.minFrequency},
            {"max_frequency", band.maxFrequency}
        });
    }

    return {
        {"running", true},
        {"auto_route", autoRoute_},
        {"power", engine_.isEnabled()},
        {"muted", engine_.isMuted()},
        {"preset", selectedPreset_.empty()
            ? Json(nullptr)
            : Json(selectedPreset_)},
        {"modified", modified_},
        {"effects", effects},
        {"equalizer", {
            {"num_bands", eq.bands.size()},
            {"bands", bands},
            {"balance", eq.balance},
            {"master_gain", eq.masterGain},
            {"filter_q", eq.filterQ},
            {"volume_leveling", eq.volumeLeveling}
        }}
    };
}

} // namespace cosmic_audio_fx
