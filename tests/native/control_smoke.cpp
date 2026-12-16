// SPDX-License-Identifier: AGPL-3.0-or-later

#include "CommandDispatcher.h"

#include <cmath>
#include <iostream>

using namespace cosmic_audio_fx;
using Json = nlohmann::json;

int main(int argc, char** argv)
{
    if (argc != 2)
        return 1;

    CosmicAudioEngine engine;
    PresetCatalog catalog;

    if (!catalog.scan(engine, argv[1], true))
        return 2;

    CommandDispatcher dispatcher(engine, catalog);

    int failures = 0;

    auto check = [&](bool passed, const char* name) {
        std::cout << (passed ? "[PASS] " : "[FAIL] ")
                  << name << '\n';

        if (!passed)
            ++failures;
    };

    auto call = [&](const std::string& method,
                    const Json& params = Json::object()) {
        return dispatcher.execute({
            {"id", 1},
            {"method", method},
            {"params", params}
        });
    };

    auto response = call("status.get");

    check(response.contains("result"),
          "Initial status");

    check(response["result"]["power"] == false,
          "Initial bypass");

    response = call("preset.list");

    check(response["result"].size() == 12,
          "All factory presets listed");

    response = call("preset.set", {
        {"name", "Music"}
    });

    check(response.contains("error"),
          "Reject preset selection while off");

    response = call("power.set", {
        {"enabled", true}
    });

    check(response["result"]["power"] == true,
          "Power enabled");

    response = call("preset.set", {
        {"name", "Music"}
    });

    check(response.contains("result"),
          "Music preset loaded");

    const float musicBass =
        engine.getEffect(
            CosmicAudioEngine::Effect::Bass);

    response = call("preset.set", {
        {"name", "Bass Boost"}
    });

    check(response.contains("result"),
          "Bass Boost preset loaded");

    const float boostedBass =
        engine.getEffect(
            CosmicAudioEngine::Effect::Bass);

    check(boostedBass > musicBass,
          "Preset changes actual DSP settings");

    response = call("effects.set", {
        {"effects", {
            {"bassboost", 8.0},
            {"clarity", 5.0}
        }}
    });

    check(response.contains("result"),
          "Batch effect update using aliases");

    check(std::abs(engine.getEffect(
              CosmicAudioEngine::Effect::Bass)
              - 8.0f) < 0.1f,
          "Bass effect updated");

    response = call("status.get");

    check(response["result"]["modified"] == true,
          "Preset marked modified");

    check(response["result"]["preset"] == "Bass Boost",
          "Selected preset retained");

    check(response["result"]["equalizer"]["bands"].size()
              == 31,
          "31 EQ bands exposed");

    const auto& bands =
        response["result"]["equalizer"]["bands"];

    bool validBands = true;

    for (const auto& band : bands) {
        const auto frequency =
            band["frequency"].get<float>();

        const auto gain =
            band["gain"].get<float>();

        validBands = validBands &&
            std::isfinite(frequency) &&
            frequency > 0 &&
            std::isfinite(gain);
    }

    check(validBands, "Valid EQ snapshot");

    const float previousBass =
        engine.getEffect(
            CosmicAudioEngine::Effect::Bass);

    response = call("effects.set", {
        {"effects", {
            {"bass", 2.0},
            {"fidelity", 999.0}
        }}
    });

    check(response.contains("error"),
          "Invalid batch rejected");

    check(engine.getEffect(
              CosmicAudioEngine::Effect::Bass)
              == previousBass,
          "Invalid batch leaves settings unchanged");

    response = call("preset.set", {
        {"name", "__invalid__"}
    });

    check(response.contains("error"),
          "Unknown preset rejected");

    response = call("invalid.method");

    check(response.contains("error"),
          "Unknown method rejected");

    response = call("power.set", {
        {"enabled", false}
    });

    check(response["result"]["power"] == false,
          "Power disabled");

    std::cout << "\nFinal status:\n"
              << call("status.get").dump(2)
              << "\n\nFailures: "
              << failures << '\n';

    return failures == 0 ? 0 : 3;
}
