// SPDX-License-Identifier: AGPL-3.0-or-later

#include "CosmicAudioEngine.h"
#include "PresetCatalog.h"
#include "CommandDispatcher.h"
#include "ControlServer.h"
#include "sndDevices_pw.h"

#include <array>
#include <chrono>
#include <csignal>
#include <filesystem>
#include <iostream>
#include <thread>

namespace pw = fxsound_linux;

using cosmic_audio_fx::CosmicAudioEngine;
using namespace std::chrono_literals;

namespace {

volatile std::sig_atomic_t running = 1;

void stopHandler(int)
{
    running = 0;
}

} // namespace

int main(int argc, char** argv)
{
    std::signal(SIGINT, stopHandler);
    std::signal(SIGTERM, stopHandler);

    bool autoRoute = false;
    std::filesystem::path preset;

    for (int i = 1; i < argc; ++i) {
        const std::string arg = argv[i];

        if (arg == "--auto-route") {
            autoRoute = true;
        } else if (arg == "--help") {
            std::cout
                << "Usage: cafx_audio_runner [--auto-route] [preset]\n";
            return 0;
        } else if (arg.rfind("--", 0) == 0 || !preset.empty()) {
            std::cerr << "Invalid argument: " << arg << '\n';
            return 1;
        } else {
            preset = arg;
        }
    }

    try {
        CosmicAudioEngine engine;

        if (!preset.empty()) {

            if (!engine.loadPreset(preset.wstring())) {
                std::cerr << "Failed to load preset\n";
                return 1;
            }
        } else {
            using Effect = CosmicAudioEngine::Effect;

            engine.setEffect(Effect::Fidelity, 3.0f);
            engine.setEffect(Effect::Ambience, 2.0f);
            engine.setEffect(Effect::Surround, 0.0f);
            engine.setEffect(Effect::DynamicBoost, 2.0f);
            engine.setEffect(Effect::Bass, 3.0f);
        }

        engine.setEnabled(true);

        cosmic_audio_fx::PresetCatalog catalog;

        if (!catalog.scan(
                engine,
                CAFX_FACTORY_PRESET_DIR,
                true))
        {
            throw std::runtime_error(
                "Cannot discover factory presets");
        }

        cosmic_audio_fx::CommandDispatcher dispatcher(
            engine, catalog, [] {
                auto devices = nlohmann::json::array();

                for (const auto& device : pw::pwListSinks()) {
                    devices.push_back({
                        {"id", device.nodeName},
                        {"name", device.description},
                        {"is_default", device.isDefault}
                    });
                }

                const auto selected = pw::pwGetSelectedOutput();

                return nlohmann::json{
                    {"selected", selected.empty()
                        ? nlohmann::json(nullptr)
                        : nlohmann::json(selected)},
                    {"devices", devices}
                };
            },
            [](const std::string& id) {
                const auto previous = pw::pwGetSelectedOutput();

                bool available = false;

                for (const auto& device : pw::pwListSinks()) {
                    if (device.nodeName == id) {
                        available = true;
                        break;
                    }
                }

                if (!available)
                    return false;

                const auto waitReady = [] {
                    for (int i = 0; i < 15; ++i) {
                        if (pw::pwConnectedAndSinkReady())
                            return true;

                        std::this_thread::sleep_for(100ms);
                    }

                    return false;
                };

                if (pw::pwSetOutput(id) && waitReady())
                    return true;

                if (!previous.empty() && previous != id) {
                    if (!pw::pwSetOutput(previous) || !waitReady()) {
                        std::cerr
                            << "Failed to restore previous output\\n";
                    }
                }

                return false;
            });

        cosmic_audio_fx::ControlServer server(
            dispatcher);

        pw::pwSetVerbose(true);

        if (!pw::pwStartup("", 0)) {
            std::cerr << "PipeWire startup failed\n";
            return 2;
        }

        struct ShutdownGuard {
            ~ShutdownGuard() {
                pw::pwShutdown("");
            }
        } shutdownGuard;

        bool ready = false;

        for (int i = 0; i < 100 && running; ++i) {
            if (pw::pwConnectedAndSinkReady()) {
                ready = true;
                break;
            }

            std::this_thread::sleep_for(100ms);
        }

        if (!ready) {
            std::cerr << "Audio streams not ready\n";
            return 3;
        }

        if (autoRoute) {
            const auto previous = pw::pwGetDefaultOutput();

            std::cout << "Previous system output: "
                      << previous << std::endl;

            pw::pwSetDefaultFxsound();

            bool activated = false;

            for (int i = 0; i < 20 && running; ++i) {
                if (pw::pwGetDefaultOutput() == "cosmic_audio_fx") {
                    activated = true;
                    break;
                }

                std::this_thread::sleep_for(100ms);
            }

            if (activated) {
                std::cout << "Automatic routing: ACTIVE"
                          << std::endl;
            } else {
                std::cerr << "Automatic routing could not be confirmed"
                          << std::endl;
            }
        }

        server.start();

        std::cout << "Control socket: "
                  << server.socketPath()
                  << std::endl;

        std::cout << "\nCosmic Audio FX is running\n"
                  << "Enhancement: ENABLED\n"
                  << "Output: "
                  << pw::pwGetSelectedOutput()
                  << "\nRoute a music player to cosmic_audio_fx."
                  << "\nPress Ctrl+C to stop.\n"
                  << std::endl;

        constexpr std::size_t frames = 1024;

        std::array<float, frames * 2> buffer{};

        uint64_t totalFrames = 0;
        uint64_t processingErrors = 0;
        uint64_t droppedFrames = 0;

        auto lastReport = std::chrono::steady_clock::now();

        // This thread acts as our dedicated audio worker.
        while (running) {
            const auto count =
                pw::pwCaptureRead(buffer.data(), frames);

            if (count > 0) {
                if (!engine.process(buffer.data(), count))
                    ++processingErrors;

                const auto written =
                    pw::pwPlaybackWrite(buffer.data(), count);

                droppedFrames += count - written;
                totalFrames += count;
            } else {
                std::this_thread::sleep_for(1ms);
            }

            const auto now =
                std::chrono::steady_clock::now();

            if (now - lastReport >= 5s) {
                const auto drift = pw::pwDrift();

                std::cout
                    << "Frames: " << totalFrames
                    << " | DSP errors: " << processingErrors
                    << " | Dropped: " << droppedFrames
                    << " | Underruns: " << drift.underruns
                    << " | Overruns: " << drift.overruns
                    << std::endl;

                lastReport = now;
            }
        }

        std::cout << "\nStopping Cosmic Audio FX..."
                  << std::endl;

        server.stop();

        return processingErrors == 0 ? 0 : 4;

    } catch (const std::exception& e) {
        std::cerr << "Engine error: " << e.what() << '\n';
        return 5;
    }
}
