// SPDX-License-Identifier: AGPL-3.0-or-later

#include <nlohmann/json.hpp>

#include <algorithm>
#include <cerrno>
#include <charconv>
#include <chrono>
#include <cmath>
#include <cstdlib>
#include <cstring>
#include <iostream>
#include <stdexcept>
#include <string>

#include <poll.h>
#include <sys/socket.h>
#include <sys/un.h>
#include <unistd.h>

using Json = nlohmann::json;
using Clock = std::chrono::steady_clock;

namespace {

constexpr std::size_t MaxResponseSize = 262144;
constexpr std::size_t MaxRequestSize = 65536;

struct SocketGuard {
    int fd = -1;

    ~SocketGuard()
    {
        if (fd >= 0)
            close(fd);
    }
};

void printHelp()
{
    std::cout <<
        "Cosmic Audio FX command-line interface\n\n"
        "Usage:\n"
        "  cosmic-audio-fx --status\n"
        "  cosmic-audio-fx --spectrum\n"
        "  cosmic-audio-fx --list-presets\n"
        "  cosmic-audio-fx --power=0|1\n"
        "  cosmic-audio-fx --preset=\"Music\"\n"
        "  cosmic-audio-fx "
            "--set_effect=\"bass:8,clarity:5\"\n"
        "  cosmic-audio-fx --num_bands=5|10|15|20|31\n"
        "  cosmic-audio-fx --reset_eq\n"
        "  cosmic-audio-fx --set_band_gain=\"0:3,1:-2\"\n"
        "  cosmic-audio-fx --set_band_freq=\"0:25\"\n"
        "  cosmic-audio-fx --balance=0\n"
        "  cosmic-audio-fx --master_gain=-3\n"
        "  cosmic-audio-fx --filter_q=1.5\n"
        "  cosmic-audio-fx --volume_leveling=2\n"
        "  cosmic-audio-fx --help\n\n"
        "Effects (0-10):\n"
        "  fidelity / clarity\n"
        "  ambience\n"
        "  surround\n"
        "  dynamicboost / dynamic_boost\n"
        "  bass / bassboost / bass_boost\n";
}

Json parseEffects(const std::string& input)
{
    if (input.empty())
        throw std::invalid_argument(
            "No effect values supplied");

    Json effects = Json::object();

    std::size_t start = 0;

    while (start < input.size()) {
        const auto comma = input.find(',', start);

        const auto pair = input.substr(
            start, comma == std::string::npos
                ? std::string::npos
                : comma - start);

        const auto colon = pair.find(':');

        if (colon == std::string::npos ||
            colon == 0 ||
            colon + 1 == pair.size())
        {
            throw std::invalid_argument(
                "Expected effect:value");
        }

        const auto name = pair.substr(0, colon);
        const auto number = pair.substr(colon + 1);

        float value = 0.0f;

        const auto parsed = std::from_chars(
            number.data(),
            number.data() + number.size(),
            value);

        if (parsed.ec != std::errc{} ||
            parsed.ptr != number.data() + number.size() ||
            !std::isfinite(value) ||
            value < 0.0f || value > 10.0f)
        {
            throw std::invalid_argument(
                "Invalid effect value: " + number);
        }

        if (effects.contains(name))
            throw std::invalid_argument(
                "Duplicate effect: " + name);

        effects[name] = value;

        if (comma == std::string::npos)
            break;

        start = comma + 1;

        if (start == input.size())
            throw std::invalid_argument(
                "Trailing comma in effect list");
    }

    return effects;
}

float parseNumber(
    const std::string& number,
    float minimum,
    float maximum)
{
    float value = 0.0f;

    const auto parsed = std::from_chars(
        number.data(),
        number.data() + number.size(),
        value);

    if (parsed.ec != std::errc{} ||
        parsed.ptr != number.data() + number.size() ||
        !std::isfinite(value) ||
        value < minimum ||
        value > maximum)
    {
        throw std::invalid_argument(
            "Invalid numeric value: " + number);
    }

    return value;
}

Json parseBands(
    const std::string& input,
    float minimum,
    float maximum)
{
    if (input.empty())
        throw std::invalid_argument(
            "No equalizer band values supplied");

    Json bands = Json::object();

    std::size_t start = 0;

    while (start < input.size()) {
        const auto comma = input.find(',', start);

        const auto pair = input.substr(
            start,
            comma == std::string::npos
                ? std::string::npos
                : comma - start);

        const auto colon = pair.find(':');

        if (colon == std::string::npos ||
            colon == 0 ||
            colon + 1 == pair.size())
        {
            throw std::invalid_argument(
                "Expected band:value");
        }

        const auto key = pair.substr(0, colon);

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
                "Invalid EQ band index: " + key);
        }

        const auto canonical = std::to_string(index);

        if (bands.contains(canonical))
            throw std::invalid_argument(
                "Duplicate EQ band: " + canonical);

        bands[canonical] = parseNumber(
            pair.substr(colon + 1),
            minimum,
            maximum);

        if (comma == std::string::npos)
            break;

        start = comma + 1;

        if (start == input.size())
            throw std::invalid_argument(
                "Trailing comma in band list");
    }

    return bands;
}

Json makeRequest(const std::string& argument)
{
    Json request = {
        {"id", 1},
        {"params", Json::object()}
    };

    if (argument == "--status") {
        request["method"] = "status.get";

    } else if (argument == "--reset_eq") {
        request["method"] = "eq.reset";

    } else if (argument == "--spectrum") {
        request["method"] = "spectrum.get";

    } else if (argument == "--list-presets") {
        request["method"] = "preset.list";

    } else if (argument == "--power=0" ||
               argument == "--power=1") {
        request["method"] = "power.set";
        request["params"]["enabled"] =
            argument == "--power=1";

    } else if (argument.rfind("--preset=", 0) == 0) {
        const auto name = argument.substr(9);

        if (name.empty())
            throw std::invalid_argument(
                "Preset name cannot be empty");

        request["method"] = "preset.set";
        request["params"]["name"] = name;

    } else if (
        argument.rfind("--set_effect=", 0) == 0)
    {
        request["method"] = "effects.set";
        request["params"]["effects"] =
            parseEffects(argument.substr(13));

    } else if (argument.rfind("--num_bands=", 0) == 0) {
        const auto value = argument.substr(12);

        if (value != "5" &&
            value != "10" &&
            value != "15" &&
            value != "20" &&
            value != "31")
        {
            throw std::invalid_argument(
                "Supported band counts: 5, 10, 15, 20, 31");
        }

        request["method"] = "eq.count.set";
        request["params"]["count"] = std::stoi(value);

    } else if (
        argument.rfind("--set_band_gain=", 0) == 0)
    {
        request["method"] = "eq.gains.set";
        request["params"]["bands"] = parseBands(
            argument.substr(16), -12.0f, 12.0f);

    } else if (
        argument.rfind("--set_band_freq=", 0) == 0)
    {
        request["method"] = "eq.frequencies.set";
        request["params"]["bands"] = parseBands(
            argument.substr(16), 1.0f, 24000.0f);

    } else if (argument.rfind("--balance=", 0) == 0) {
        request["method"] = "eq.balance.set";
        request["params"]["value"] = parseNumber(
            argument.substr(10), -20.0f, 20.0f);

    } else if (
        argument.rfind("--master_gain=", 0) == 0)
    {
        request["method"] = "eq.master_gain.set";
        request["params"]["value"] = parseNumber(
            argument.substr(14), -20.0f, 20.0f);

    } else if (argument.rfind("--filter_q=", 0) == 0) {
        request["method"] = "eq.filter_q.set";
        request["params"]["value"] = parseNumber(
            argument.substr(11), 1.0f, 3.0f);

    } else if (
        argument.rfind("--volume_leveling=", 0) == 0)
    {
        request["method"] = "eq.volume_leveling.set";
        request["params"]["value"] = parseNumber(
            argument.substr(18), 0.0f, 4.0f);

    } else {
        throw std::invalid_argument(
            "Unknown or invalid option: " + argument);
    }

    return request;
}

void waitFor(
    int fd,
    short events,
    Clock::time_point deadline)
{
    while (true) {
        const auto remaining =
            std::chrono::duration_cast<
                std::chrono::milliseconds>(
                    deadline - Clock::now()).count();

        if (remaining <= 0)
            throw std::runtime_error(
                "Control request timed out");

        pollfd descriptor{fd, events, 0};

        const int result = poll(
            &descriptor, 1,
            static_cast<int>(remaining));

        if (result < 0 && errno == EINTR)
            continue;

        if (result == 0)
            throw std::runtime_error(
                "Control request timed out");

        if (result < 0 ||
            (descriptor.revents & POLLNVAL))
        {
            throw std::runtime_error(
                "Control socket polling failed");
        }

        if (descriptor.revents &
            (events | POLLHUP | POLLERR))
        {
            return;
        }
    }
}

Json sendRequest(const Json& request)
{
    const char* runtime = std::getenv(
        "XDG_RUNTIME_DIR");

    if (!runtime || !*runtime)
        throw std::runtime_error(
            "XDG_RUNTIME_DIR is unavailable");

    const std::string path =
        std::string(runtime) +
        "/cosmic-audio-fx/control.sock";

    sockaddr_un address{};
    address.sun_family = AF_UNIX;

    if (path.size() >= sizeof(address.sun_path))
        throw std::runtime_error(
            "Control socket path too long");

    std::memcpy(
        address.sun_path,
        path.c_str(),
        path.size() + 1);

    SocketGuard client{
        socket(AF_UNIX,
               SOCK_STREAM | SOCK_CLOEXEC |
                   SOCK_NONBLOCK,
               0)
    };

    if (client.fd < 0)
        throw std::runtime_error(
            "Cannot create control socket");

    const auto deadline =
        Clock::now() + std::chrono::seconds(5);

    if (connect(
            client.fd,
            reinterpret_cast<sockaddr*>(&address),
            sizeof(address)) < 0)
    {
        if (errno != EINPROGRESS)
            throw std::runtime_error(
                std::string("Cannot connect to engine: ") +
                std::strerror(errno));

        waitFor(client.fd, POLLOUT, deadline);

        int error = 0;
        socklen_t length = sizeof(error);

        if (getsockopt(
                client.fd, SOL_SOCKET, SO_ERROR,
                &error, &length) < 0 ||
            error != 0)
        {
            throw std::runtime_error(
                "Control connection failed");
        }
    }

    ucred credentials{};
    socklen_t length = sizeof(credentials);

    if (getsockopt(
            client.fd, SOL_SOCKET, SO_PEERCRED,
            &credentials, &length) < 0 ||
        credentials.uid != geteuid())
    {
        throw std::runtime_error(
            "Control server identity check failed");
    }

    const auto payload = request.dump() + "\n";

    if (payload.size() > MaxRequestSize)
        throw std::runtime_error(
            "Request exceeds maximum size");

    std::size_t offset = 0;

    while (offset < payload.size()) {
        waitFor(client.fd, POLLOUT, deadline);

        const auto count = send(
            client.fd,
            payload.data() + offset,
            payload.size() - offset,
            MSG_NOSIGNAL);

        if (count < 0 &&
            (errno == EINTR || errno == EAGAIN ||
             errno == EWOULDBLOCK))
        {
            continue;
        }

        if (count <= 0)
            throw std::runtime_error(
                "Control request failed");

        offset += static_cast<std::size_t>(count);
    }

    std::string response;
    char buffer[4096];

    while (true) {
        waitFor(client.fd, POLLIN, deadline);

        const auto count = recv(
            client.fd, buffer, sizeof(buffer), 0);

        if (count < 0 &&
            (errno == EINTR || errno == EAGAIN ||
             errno == EWOULDBLOCK))
        {
            continue;
        }

        if (count <= 0)
            throw std::runtime_error(
                "Incomplete control response");

        response.append(
            buffer,
            static_cast<std::size_t>(count));

        if (response.size() > MaxResponseSize)
            throw std::runtime_error(
                "Response exceeds maximum size");

        const auto newline = response.find('\n');

        if (newline != std::string::npos) {
            return Json::parse(
                response.substr(0, newline));
        }
    }
}

} // namespace

int main(int argc, char** argv)
{
    try {
        if (argc == 2 &&
            std::string(argv[1]) == "--help")
        {
            printHelp();
            return 0;
        }

        if (argc != 2)
            throw std::invalid_argument(
                "Specify one command. See --help.");

        const auto request = makeRequest(argv[1]);
        const auto response = sendRequest(request);

        if (!response.is_object() ||
            response.value("id", Json(nullptr)) !=
                request.at("id"))
        {
            throw std::runtime_error(
                "Invalid control response");
        }

        if (response.contains("error")) {
            std::cerr
                << response.at("error").dump(2)
                << '\n';

            return 3;
        }

        std::cout
            << response.at("result").dump(2)
            << '\n';

        return 0;

    } catch (const std::exception& error) {
        std::cerr << "Cosmic Audio FX: "
                  << error.what() << '\n';

        return 1;
    }
}
