// SPDX-License-Identifier: AGPL-3.0-or-later

#include "SettingsStore.h"
#include "CustomPresetStore.h"

#include <cstdlib>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <stdexcept>

using cosmic_audio_fx::SettingsStore;
using Json = nlohmann::json;

int main()
{
    char directory[] = "/tmp/cafx-settings-XXXXXX";

    if (!::mkdtemp(directory))
        return 1;

    struct Cleanup {
        std::filesystem::path path;

        ~Cleanup() {
            std::error_code error;
            std::filesystem::remove_all(path, error);
        }
    } cleanup{directory};

    SettingsStore store(
        cleanup.path / "config" / "settings.json");

    int failures = 0;

    auto check = [&](bool passed, const char* description) {
        std::cout << (passed ? "[PASS] " : "[FAIL] ")
                  << description << '\n';

        if (!passed)
            ++failures;
    };

    auto rejects = [](auto operation) {
        try {
            operation();
            return false;
        } catch (const std::exception&) {
            return true;
        }
    };

    check(!store.load().has_value(),
          "Missing settings file handled");

    Json settings = {
        {"power", true},
        {"preset", "Music"},
        {"auto_route", true},
        {"output", "test-device"},
        {"effects", {{"bass", 4.5}}},
        {"equalizer", {{"num_bands", 15}}}
    };

    store.save(settings);

    check(std::filesystem::exists(store.path()),
          "Settings file created");

    check(store.load().value() == settings,
          "Settings round-trip");

    settings["preset"] = "Bass Boost";
    settings["power"] = false;

    store.save(settings);

    check(store.load().value() == settings,
          "Existing settings atomically replaced");

    check(rejects([&] {
        store.save(Json::array());
    }), "Invalid settings rejected");

    check(store.load().value() == settings,
          "Rejected write preserves previous settings");

    check(std::distance(
              std::filesystem::directory_iterator(
                  store.path().parent_path()),
              std::filesystem::directory_iterator{}) == 1,
          "No temporary files left behind");

    {
        std::ofstream file(store.path());
        file << "{ broken json";
    }

    check(rejects([&] {
        store.load();
    }), "Corrupted JSON detected");

    {
        std::ofstream file(store.path());
        file << R"({"version":999,"settings":{}})";
    }

    check(rejects([&] {
        store.load();
    }), "Unsupported version rejected");

    store.save(settings);

    check(store.load().value() == settings,
          "Recovery by writing valid settings");


    using cosmic_audio_fx::CustomPresetStore;

    const auto presetPath =
        cleanup.path / "presets.json";

    CustomPresetStore custom(
        presetPath, {"Music", "Bass Boost"});

    check(custom.entries().empty(),
          "Custom preset collection initially empty");

    Json snapshot = {
        {"power", true},
        {"auto_route", true},
        {"output", "test-device"},
        {"effects", {{"bass", 4.5}}},
        {"equalizer", {{"num_bands", 15}}}
    };

    custom.create("Studio", snapshot);

    check(custom.contains("Studio"),
          "Custom preset created");

    check(custom.get("Studio") == Json({
        {"effects", snapshot["effects"]},
        {"equalizer", snapshot["equalizer"]}
    }), "Preset contains sound configuration only");

    check(!custom.get("Studio").contains("power") &&
          !custom.get("Studio").contains("output") &&
          !custom.get("Studio").contains("auto_route"),
          "Application settings excluded from preset");

    check(rejects([&] {
        custom.create("Studio", snapshot);
    }), "Duplicate preset rejected");

    check(rejects([&] {
        custom.create("Music", snapshot);
    }), "Factory preset name protected");

    check(rejects([&] {
        custom.update("Bass Boost", snapshot);
    }), "Factory overwrite rejected");

    check(rejects([&] {
        custom.remove("Music");
    }), "Factory deletion rejected");

    check(rejects([&] {
        custom.create("", snapshot);
    }), "Empty preset name rejected");

    check(rejects([&] {
        custom.create("../invalid", snapshot);
    }), "Unsafe preset name rejected");

    snapshot["effects"]["bass"] = 7.0;

    custom.update("Studio", snapshot);

    check(custom.get("Studio")["effects"]["bass"] == 7.0,
          "Custom preset updated");

    custom.rename("Studio", "Headphones");

    check(!custom.contains("Studio") &&
          custom.contains("Headphones"),
          "Custom preset renamed");

    check(rejects([&] {
        custom.rename("Headphones", "Music");
    }), "Rename to factory preset rejected");

    check(rejects([&] {
        custom.update("Missing", snapshot);
    }), "Overwrite requires existing custom preset");

    CustomPresetStore reopened(
        presetPath, {"Music", "Bass Boost"});

    check(reopened.entries() == custom.entries(),
          "Custom presets survive reopening");

    check(reopened.get("Headphones")["effects"]["bass"] == 7.0,
          "Custom preset values restored exactly");

    const auto previous = reopened.entries();

    check(rejects([&] {
        reopened.update("Headphones", Json::object());
    }), "Invalid preset data rejected");

    check(reopened.entries() == previous,
          "Invalid update preserves existing preset");

    reopened.remove("Headphones");

    check(reopened.entries().empty(),
          "Custom preset deleted");

    CustomPresetStore afterDeletion(
        presetPath, {"Music", "Bass Boost"});

    check(afterDeletion.entries().empty(),
          "Preset deletion persisted");

    SettingsStore corrupt(presetPath);
    corrupt.save(Json({
        {"Broken", {{"effects", 123}}}
    }));

    check(rejects([&] {
        CustomPresetStore invalid(presetPath);
    }), "Invalid stored preset detected");

    check(corrupt.load().value().contains("Broken"),
          "Invalid stored data preserved for recovery");

    std::cout << "\nFailures: " << failures << '\n';

    return failures == 0 ? 0 : 2;
}
