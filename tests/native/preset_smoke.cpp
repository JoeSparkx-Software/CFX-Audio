// SPDX-License-Identifier: AGPL-3.0-or-later

#include "CosmicAudioEngine.h"
#include "PresetCatalog.h"

#include <iostream>

using namespace cosmic_audio_fx;

int main(int argc, char** argv)
{
    if (argc != 2) {
        std::cerr << "Expected preset directory\n";
        return 1;
    }

    CosmicAudioEngine engine;
    PresetCatalog catalog;

    if (!catalog.scan(engine, argv[1], true)) {
        std::cerr << "Preset discovery failed\n";
        return 2;
    }

    std::wcout << L"Discovered "
               << catalog.entries().size()
               << L" presets\n\n";

    engine.setEnabled(true);

    for (const auto& preset : catalog.entries()) {
        std::wcout
            << L"Preset: " << preset.name
            << L"\n  File: "
            << preset.path.filename().wstring()
            << L'\n';

        const auto* found = catalog.find(preset.name);

        if (!found) {
            std::cerr << "Preset lookup failed\n";
            return 3;
        }

        if (!engine.loadPreset(found->path.wstring())) {
            std::cerr << "Preset loading failed\n";
            return 4;
        }

        if (!engine.isEnabled()) {
            std::cerr << "Preset changed engine power\n";
            return 5;
        }

        std::wcout << L"  Fidelity: "
            << engine.getEffect(
                CosmicAudioEngine::Effect::Fidelity)
            << L"\n  Ambience: "
            << engine.getEffect(
                CosmicAudioEngine::Effect::Ambience)
            << L"\n  Surround: "
            << engine.getEffect(
                CosmicAudioEngine::Effect::Surround)
            << L"\n  Dynamic boost: "
            << engine.getEffect(
                CosmicAudioEngine::Effect::DynamicBoost)
            << L"\n  Bass: "
            << engine.getEffect(
                CosmicAudioEngine::Effect::Bass)
            << L"\n  EQ bands: "
            << engine.equalizerBandCount()
            << L"\n  [PASS]\n\n";
    }

    if (catalog.find(L"__invalid_preset__")) {
        std::cerr << "Invalid preset lookup succeeded\n";
        return 6;
    }

    std::wcout << L"All preset tests passed\n";

    return 0;
}
