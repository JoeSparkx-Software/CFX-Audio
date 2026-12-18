// SPDX-License-Identifier: AGPL-3.0-or-later

#include "SettingsStore.h"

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

    std::cout << "\nFailures: " << failures << '\n';

    return failures == 0 ? 0 : 2;
}
