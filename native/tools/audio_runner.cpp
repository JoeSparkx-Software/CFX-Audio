// SPDX-License-Identifier: AGPL-3.0-or-later

#include "CosmicAudioEngine.h"
#include "PresetCatalog.h"
#include "CommandDispatcher.h"
#include "ControlServer.h"
#include "SettingsStore.h"
#include "sndDevices_pw.h"

#include <array>
#include <atomic>
#include <functional>
#include <optional>
#include <chrono>
#include <csignal>
#include <filesystem>
#include <cstdlib>
#include <iostream>
#include <thread>
#include <cerrno>
#include <stdexcept>
#include <fcntl.h>
#include <sys/file.h>
#include <sys/stat.h>
#include <unistd.h>

namespace pw = fxsound_linux;

using cfx_audio::CosmicAudioEngine;
using namespace std::chrono_literals;

namespace {

using Json = nlohmann::json;
using cfx_audio::SettingsStore;

class SettingsAutosave final {
public:
    using Snapshot = std::function<Json()>;

    SettingsAutosave(
        const SettingsStore& store,
        Snapshot snapshot,
        std::optional<Json> previous)
        : store_(store),
          snapshot_(std::move(snapshot)),
          saved_(std::move(previous)),
          worker_([this] { run(); })
    {
    }

    ~SettingsAutosave()
    {
        stop();
    }

    SettingsAutosave(const SettingsAutosave&) = delete;
    SettingsAutosave& operator=(const SettingsAutosave&) = delete;

    void stop()
    {
        if (!worker_.joinable())
            return;

        stopping_.store(true);
        worker_.join();

        try {
            saveIfChanged(snapshot_());
        } catch (const std::exception& error) {
            std::cerr << "[settings] final save failed: "
                      << error.what() << '\n';
        }
    }

private:
    void saveIfChanged(const Json& current)
    {
        if (saved_ && *saved_ == current)
            return;

        store_.save(current);
        saved_.emplace(current);

        std::cout << "[settings] saved\n";
    }

    void run()
    {
        Json observed;
        auto lastChange = std::chrono::steady_clock::now();

        while (!stopping_.load()) {
            try {
                const auto current = snapshot_();
                const auto now = std::chrono::steady_clock::now();

                if (current != observed) {
                    observed = current;
                    lastChange = now;
                } else if (now - lastChange >= 750ms) {
                    saveIfChanged(current);
                }
            } catch (const std::exception& error) {
                std::cerr << "[settings] autosave failed: "
                          << error.what() << '\n';

                std::this_thread::sleep_for(1s);
            }

            std::this_thread::sleep_for(250ms);
        }
    }

    const SettingsStore& store_;
    Snapshot snapshot_;
    std::optional<Json> saved_;
    std::atomic<bool> stopping_{false};
    std::thread worker_;
};

class EngineAlreadyRunning final : public std::runtime_error {
public:
    using std::runtime_error::runtime_error;
};

class EngineInstanceLock final {
public:
    EngineInstanceLock()
    {
        const auto directory =
            cfx_audio::ControlServer::socketPath().parent_path();

        if (::mkdir(directory.c_str(), 0700) < 0 &&
            errno != EEXIST)
        {
            throw std::runtime_error(
                "Cannot create engine runtime directory");
        }

        struct stat info{};

        if (::lstat(directory.c_str(), &info) < 0 ||
            !S_ISDIR(info.st_mode) ||
            info.st_uid != ::geteuid() ||
            (info.st_mode & 0077) != 0)
        {
            throw std::runtime_error(
                "Unsafe engine runtime directory");
        }

        const auto path = directory / "engine.lock";

        fd_ = ::open(
            path.c_str(),
            O_CREAT | O_RDWR | O_CLOEXEC | O_NOFOLLOW,
            0600);

        if (fd_ < 0)
            throw std::runtime_error(
                "Cannot open engine lock");

        if (::flock(fd_, LOCK_EX | LOCK_NB) < 0) {
            const int error = errno;

            ::close(fd_);
            fd_ = -1;

            if (error == EWOULDBLOCK || error == EAGAIN)
                throw EngineAlreadyRunning(
                    "CFX Audio is already running");

            throw std::runtime_error(
                "Cannot acquire engine lock");
        }
    }

    ~EngineInstanceLock()
    {
        if (fd_ >= 0)
            ::close(fd_);
    }

    EngineInstanceLock(const EngineInstanceLock&) = delete;
    EngineInstanceLock& operator=(const EngineInstanceLock&) = delete;

private:
    int fd_ = -1;
};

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
    std::optional<bool> routeOverride;
    std::filesystem::path preset;

    for (int i = 1; i < argc; ++i) {
        const std::string arg = argv[i];

        if (arg == "--auto-route") {
            routeOverride = true;
        } else if (arg == "--manual-route") {
            routeOverride = false;
        } else if (arg == "--help") {
            std::cout
                << "Usage: cafx_audio_runner [--auto-route | --manual-route] [preset]\n";
            return 0;
        } else if (arg.rfind("--", 0) == 0 || !preset.empty()) {
            std::cerr << "Invalid argument: " << arg << '\n';
            return 1;
        } else {
            preset = arg;
        }
    }

    try {
        EngineInstanceLock instanceLock;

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

        cfx_audio::PresetCatalog catalog;

        const char* presetDirOverride =
            std::getenv("CFX_FACTORY_PRESET_DIR");

        const std::filesystem::path factoryPresetDir =
            presetDirOverride && presetDirOverride[0] != '\0'
                ? presetDirOverride
                : CAFX_FACTORY_PRESET_DIR;

        if (!catalog.scan(
                engine,
                factoryPresetDir,
                true))
        {
            throw std::runtime_error(
                "Cannot discover factory presets");
        }

        cfx_audio::CommandDispatcher dispatcher(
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
                    {"devices", devices},
                    {"system_output", pw::pwGetDefaultOutput()}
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

        try {
            dispatcher.loadCustomPresets(
                cfx_audio::CustomPresetStore::defaultPath());

            std::cout << "[presets] custom library loaded\n";
        } catch (const std::exception& error) {
            std::cerr << "[presets] cannot load: "
                      << error.what()
                      << "\n[presets] custom storage unavailable\n";
        }

        std::optional<SettingsStore> settingsStore;
        std::optional<Json> savedSettings;
        std::string preferredOutput;

        const auto defaults = dispatcher.snapshotSettings();

        try {
            settingsStore.emplace(SettingsStore::defaultPath());

            if (const auto loaded = settingsStore->load()) {
                const bool savedRoute =
                    loaded->value("auto_route", false);

                const auto savedOutput =
                    loaded->value("output", std::string{});

                if (preset.empty()) {
                    try {
                        dispatcher.restoreSettings(*loaded);
                    } catch (...) {
                        dispatcher.restoreSettings(defaults);
                        throw;
                    }
                }

                autoRoute = savedRoute;
                preferredOutput = savedOutput;
                savedSettings.emplace(*loaded);

                std::cout << "[settings] restored saved configuration\n";
            }
        } catch (const std::exception& error) {
            std::cerr << "[settings] cannot load: "
                      << error.what()
                      << "\n[settings] saving disabled for this session\n";

            settingsStore.reset();
            savedSettings.reset();
        }

        if (routeOverride.has_value())
            autoRoute = *routeOverride;

        dispatcher.execute({
            {"id", 1},
            {"method", "routing.auto.set"},
            {"params", {{"enabled", autoRoute}}}
        });

        cfx_audio::ControlServer server(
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

        if (!preferredOutput.empty() &&
            preferredOutput != pw::pwGetSelectedOutput())
        {
            const auto result = dispatcher.execute({
                {"id", 1},
                {"method", "device.set"},
                {"params", {{"id", preferredOutput}}}
            });

            if (result.contains("error")) {
                std::cerr
                    << "[settings] saved output unavailable; "
                    << "using current output\n";
            }
        }

        if (autoRoute) {
            const auto previous = pw::pwGetDefaultOutput();

            std::cout << "Previous system output: "
                      << previous << std::endl;

            pw::pwSetDefaultFxsound();

            bool activated = false;

            for (int i = 0; i < 50 && running; ++i) {
                if (pw::pwGetDefaultOutput() == "cfx_audio") {
                    activated = true;
                    break;
                }

                std::this_thread::sleep_for(100ms);
            }

            // Do not leave a running but unconfirmed automatic route.
            // The shutdown guard releases PipeWire resources before the
            // service manager retries this transient startup failure.
            if (!running)
                return 0;

            if (!activated) {
                std::cerr
                    << "Automatic routing could not be confirmed; "
                    << "exiting for service retry"
                    << std::endl;
                return 7;
            }

            std::cout << "Automatic routing: ACTIVE"
                      << std::endl;
        }

        server.start();

        std::optional<SettingsAutosave> autosave;

        if (settingsStore) {
            autosave.emplace(
                *settingsStore,
                [&dispatcher] {
                    auto settings = dispatcher.snapshotSettings();
                    settings["output"] = pw::pwGetSelectedOutput();

                    return settings;
                },
                savedSettings);
        }

        std::cout << "Control socket: "
                  << server.socketPath()
                  << std::endl;

        std::cout << "\nCFX Audio is running\n"
                  << "Enhancement: "
                  << (engine.isEnabled() ? "ENABLED" : "BYPASSED")
                  << '\n'
                  << "Output: "
                  << pw::pwGetSelectedOutput()
                  << "\nRoute a music player to cfx_audio."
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

        std::cout << "\nStopping CFX Audio..."
                  << std::endl;

        server.stop();

        if (autosave)
            autosave->stop();

        return processingErrors == 0 ? 0 : 4;

    } catch (const EngineAlreadyRunning& error) {
        std::cerr << error.what() << '\n';
        return 6;

    } catch (const std::exception& e) {
        std::cerr << "Engine error: " << e.what() << '\n';
        return 5;
    }
}
