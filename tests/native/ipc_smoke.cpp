// SPDX-License-Identifier: AGPL-3.0-or-later

#include "CosmicAudioEngine.h"
#include "PresetCatalog.h"
#include "CommandDispatcher.h"
#include "ControlServer.h"

#include <cerrno>
#include <cmath>
#include <cstring>
#include <filesystem>
#include <iostream>
#include <stdexcept>
#include <string>

#include <sys/socket.h>
#include <sys/stat.h>
#include <sys/un.h>
#include <unistd.h>

using namespace cosmic_audio_fx;
using Json = nlohmann::json;

namespace {

struct SocketGuard {
    int fd = -1;

    ~SocketGuard()
    {
        if (fd >= 0)
            close(fd);
    }
};

Json request(const std::string& message)
{
    SocketGuard client{
        socket(AF_UNIX, SOCK_STREAM | SOCK_CLOEXEC, 0)
    };

    if (client.fd < 0)
        throw std::runtime_error("Socket creation failed");

    timeval timeout{5, 0};

    if (setsockopt(
            client.fd, SOL_SOCKET, SO_RCVTIMEO,
            &timeout, sizeof(timeout)) < 0 ||
        setsockopt(
            client.fd, SOL_SOCKET, SO_SNDTIMEO,
            &timeout, sizeof(timeout)) < 0)
    {
        throw std::runtime_error("Timeout setup failed");
    }

    sockaddr_un address{};
    address.sun_family = AF_UNIX;

    const auto path = ControlServer::socketPath().string();

    if (path.size() >= sizeof(address.sun_path))
        throw std::runtime_error("Socket path too long");

    std::memcpy(
        address.sun_path, path.c_str(), path.size() + 1);

    if (connect(
            client.fd,
            reinterpret_cast<sockaddr*>(&address),
            sizeof(address)) < 0)
    {
        throw std::runtime_error("Connection failed");
    }

    const auto payload = message + "\n";

    std::size_t offset = 0;

    while (offset < payload.size()) {
        const auto count = send(
            client.fd,
            payload.data() + offset,
            payload.size() - offset,
            MSG_NOSIGNAL);

        if (count < 0 && errno == EINTR)
            continue;

        if (count <= 0)
            throw std::runtime_error("Send failed");

        offset += static_cast<std::size_t>(count);
    }

    std::string response;
    char buffer[4096];

    while (response.size() < 262144) {
        const auto count = recv(
            client.fd, buffer, sizeof(buffer), 0);

        if (count < 0 && errno == EINTR)
            continue;

        if (count <= 0)
            break;

        response.append(
            buffer, static_cast<std::size_t>(count));

        const auto newline = response.find('\n');

        if (newline != std::string::npos)
            return Json::parse(
                response.substr(0, newline));
    }

    throw std::runtime_error("Incomplete IPC response");
}

Json call(
    const std::string& method,
    const Json& params = Json::object())
{
    return request(Json({
        {"id", 1},
        {"method", method},
        {"params", params}
    }).dump());
}

} // namespace

int main(int argc, char** argv)
{
    if (argc != 2)
        return 1;

    try {
        CosmicAudioEngine engine;
        PresetCatalog catalog;

        if (!catalog.scan(engine, argv[1], true))
            return 2;

        CommandDispatcher dispatcher(engine, catalog);
        ControlServer server(dispatcher);

        int failures = 0;

        auto check = [&](bool passed, const char* name) {
            std::cout << (passed ? "[PASS] " : "[FAIL] ")
                      << name << '\n';

            if (!passed)
                ++failures;
        };

        server.start();

        const auto path = ControlServer::socketPath();

        check(std::filesystem::exists(path),
              "Socket created");

        struct stat info{};

        check(
            lstat(path.c_str(), &info) == 0 &&
            S_ISSOCK(info.st_mode) &&
            (info.st_mode & 0777) == 0600,
            "Socket permissions are restricted");

        bool duplicateRejected = false;

        try {
            ControlServer duplicate(dispatcher);
            duplicate.start();
        } catch (const std::exception&) {
            duplicateRejected = true;
        }

        check(duplicateRejected,
              "Duplicate control server rejected");

        check(call("status.get").contains("result"),
              "Original server remains operational");

        auto response = call("preset.list");

        check(response.at("result").size() == 12,
              "Factory presets available over IPC");

        response = call("power.set", {
            {"enabled", true}
        });

        check(response.at("result").at("power") == true,
              "Power enabled over IPC");

        response = call("preset.set", {
            {"name", "Music"}
        });

        check(response.contains("result"),
              "Music preset selected over IPC");

        response = call("effects.set", {
            {"effects", {{"bass", 8.0}}}
        });

        check(response.contains("result"),
              "Effect updated over IPC");

        response = call("status.get");

        check(
            response.at("result").at("effects").at("bass")
                == 8.0,
            "Effect change reflected in engine status");

        check(call("eq.count.set", {
            {"count", 10}
        }).contains("result"),
              "Change EQ resolution over IPC");

        check(call("eq.gains.set", {
            {"bands", {{"0", 3.0}, {"1", -2.0}}}
        }).contains("result"),
              "Change EQ gains over IPC");

        response = call("status.get");

        auto eq = response.at("result").at("equalizer");

        check(eq.at("num_bands") == 10,
              "EQ resolution readback");

        check(std::abs(
            eq.at("bands").at(0).at("gain").get<float>()
                - 3.0f) < 0.15f,
              "EQ gain readback");

        check(call("eq.frequencies.set", {
            {"bands", {{"0", 75.0}}}
        }).contains("result"),
              "Change EQ frequency over IPC");

        response = call("status.get");

        check(std::abs(
            response.at("result").at("equalizer")
                .at("bands").at(0)
                .at("frequency").get<float>()
                - 75.0f) < 0.15f,
              "EQ frequency readback");

        check(call("eq.balance.set", {
            {"value", -5.0}
        }).contains("result"),
              "Set balance over IPC");

        check(call("eq.master_gain.set", {
            {"value", -3.0}
        }).contains("result"),
              "Set master gain over IPC");

        check(call("eq.filter_q.set", {
            {"value", 2.0}
        }).contains("result"),
              "Set filter Q over IPC");

        check(call("eq.volume_leveling.set", {
            {"value", 2.0}
        }).contains("result"),
              "Set volume leveling over IPC");

        response = call("status.get");
        eq = response.at("result").at("equalizer");

        check(eq.at("balance") == -5.0,
              "Balance readback");

        check(eq.at("master_gain") == -3.0,
              "Master gain readback");

        check(eq.at("filter_q") == 2.0,
              "Filter Q readback");

        check(eq.at("volume_leveling") == 2.0,
              "Volume leveling readback");

        check(call("eq.count.set", {
            {"count", 7}
        }).contains("error"),
              "Reject unsupported EQ resolution");

        check(call("eq.count.set", {
            {"count", 10.5}
        }).contains("error"),
              "Reject fractional EQ resolution");

        check(call("eq.gains.set", {
            {"bands", {{"0", 5.0}, {"1", 99.0}}}
        }).contains("error"),
              "Reject invalid EQ gain batch");

        response = call("status.get");

        check(std::abs(
            response.at("result").at("equalizer")
                .at("bands").at(0)
                .at("gain").get<float>()
                - 3.0f) < 0.15f,
              "Invalid EQ batch preserves gain");

        check(call("eq.frequencies.set", {
            {"bands", {{"0", 99999.0}}}
        }).contains("error"),
              "Reject invalid EQ frequency");

        check(call("eq.balance.set", {
            {"value", true}
        }).contains("error"),
              "Reject nonnumeric EQ setting");

        check(request("{broken json").contains("error"),
              "Malformed JSON rejected");

        check(call("unknown.method").contains("error"),
              "Unknown command rejected");

        check(call("status.get").contains("result"),
              "Server survives invalid requests");

        server.stop();

        check(!std::filesystem::exists(path),
              "Socket removed on shutdown");

        server.start();

        check(call("status.get").contains("result"),
              "Server successfully restarted");

        server.stop();

        check(!std::filesystem::exists(path),
              "Repeated shutdown removes socket");

        std::cout << "\nFailures: "
                  << failures << '\n';

        return failures == 0 ? 0 : 3;

    } catch (const std::exception& error) {
        std::cerr << error.what() << '\n';
        return 4;
    }
}
