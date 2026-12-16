// SPDX-License-Identifier: AGPL-3.0-or-later

#pragma once

#include <atomic>
#include <filesystem>
#include <thread>

namespace cosmic_audio_fx {

class CommandDispatcher;

class ControlServer final {
public:
    explicit ControlServer(
        CommandDispatcher& dispatcher);

    ~ControlServer();

    ControlServer(const ControlServer&) = delete;
    ControlServer& operator=(const ControlServer&) = delete;

    void start();
    void stop() noexcept;

    static std::filesystem::path socketPath();

private:
    void run();
    void handleClient(int client);

    CommandDispatcher& dispatcher_;

    std::atomic<bool> running_{false};
    std::thread worker_;

    int socket_ = -1;
    int lock_ = -1;

    bool ownsSocket_ = false;
    std::filesystem::path path_;
};

} // namespace cosmic_audio_fx
