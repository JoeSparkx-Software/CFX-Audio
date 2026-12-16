// SPDX-License-Identifier: AGPL-3.0-or-later

#include "ControlServer.h"
#include "CommandDispatcher.h"

#include <cerrno>
#include <cstdlib>
#include <cstring>
#include <stdexcept>
#include <string>

#include <fcntl.h>
#include <poll.h>
#include <sys/file.h>
#include <sys/socket.h>
#include <sys/stat.h>
#include <sys/un.h>
#include <unistd.h>

namespace cosmic_audio_fx {

namespace {

constexpr std::size_t MaxRequestSize = 65536;

void sendAll(int fd, const std::string& data)
{
    std::size_t offset = 0;

    while (offset < data.size()) {
        const auto count = send(
            fd,
            data.data() + offset,
            data.size() - offset,
            MSG_NOSIGNAL);

        if (count < 0 && errno == EINTR)
            continue;

        if (count <= 0)
            return;

        offset += static_cast<std::size_t>(count);
    }
}

} // namespace

ControlServer::ControlServer(
    CommandDispatcher& dispatcher)
    : dispatcher_(dispatcher)
{
}

ControlServer::~ControlServer()
{
    stop();
}

std::filesystem::path ControlServer::socketPath()
{
    const char* runtime = std::getenv("XDG_RUNTIME_DIR");

    if (!runtime || !*runtime)
        throw std::runtime_error(
            "XDG_RUNTIME_DIR is unavailable");

    return std::filesystem::path(runtime)
        / "cosmic-audio-fx"
        / "control.sock";
}

void ControlServer::start()
{
    if (running_)
        return;

    try {
        path_ = socketPath();

        const auto directory = path_.parent_path();

        if (mkdir(directory.c_str(), 0700) < 0 &&
            errno != EEXIST)
        {
            throw std::runtime_error(
                "Cannot create control directory");
        }

        struct stat info{};

        if (lstat(directory.c_str(), &info) < 0 ||
            !S_ISDIR(info.st_mode) ||
            info.st_uid != geteuid() ||
            (info.st_mode & 0077) != 0)
        {
            throw std::runtime_error(
                "Unsafe control directory");
        }

        const auto lockPath = directory / "control.lock";

        lock_ = open(
            lockPath.c_str(),
            O_CREAT | O_RDWR | O_CLOEXEC |
                O_NOFOLLOW,
            0600);

        if (lock_ < 0 ||
            flock(lock_, LOCK_EX | LOCK_NB) < 0)
        {
            throw std::runtime_error(
                "Another control server may be running");
        }

        socket_ = socket(
            AF_UNIX,
            SOCK_STREAM | SOCK_CLOEXEC |
                SOCK_NONBLOCK,
            0);

        if (socket_ < 0)
            throw std::runtime_error(
                "Cannot create control socket");

        sockaddr_un address{};
        address.sun_family = AF_UNIX;

        const auto name = path_.string();

        if (name.size() >= sizeof(address.sun_path))
            throw std::runtime_error(
                "Control socket path too long");

        std::memcpy(
            address.sun_path,
            name.c_str(),
            name.size() + 1);

        // Remove a stale socket only after taking the lock.
        if (lstat(path_.c_str(), &info) == 0) {
            if (!S_ISSOCK(info.st_mode) ||
                info.st_uid != geteuid())
            {
                throw std::runtime_error(
                    "Unsafe existing socket path");
            }

            if (unlink(path_.c_str()) < 0)
                throw std::runtime_error(
                    "Cannot remove stale socket");
        }

        if (bind(
                socket_,
                reinterpret_cast<sockaddr*>(&address),
                sizeof(address)) < 0)
        {
            throw std::runtime_error(
                "Cannot bind control socket");
        }

        ownsSocket_ = true;

        if (chmod(path_.c_str(), 0600) < 0)
            throw std::runtime_error(
                "Cannot restrict socket permissions");

        if (listen(socket_, 8) < 0)
            throw std::runtime_error(
                "Cannot listen on control socket");

        running_ = true;

        worker_ = std::thread(
            &ControlServer::run, this);

    } catch (...) {
        stop();
        throw;
    }
}

void ControlServer::stop() noexcept
{
    running_ = false;

    if (worker_.joinable())
        worker_.join();

    if (socket_ >= 0) {
        close(socket_);
        socket_ = -1;
    }

    if (ownsSocket_) {
        unlink(path_.c_str());
        ownsSocket_ = false;
    }

    if (lock_ >= 0) {
        close(lock_);
        lock_ = -1;
    }
}

void ControlServer::run()
{
    while (running_) {
        pollfd descriptor{
            socket_, POLLIN, 0
        };

        const int ready = poll(
            &descriptor, 1, 100);

        if (ready <= 0 ||
            !(descriptor.revents & POLLIN))
        {
            continue;
        }

        const int client = accept4(
            socket_, nullptr, nullptr,
            SOCK_CLOEXEC);

        if (client < 0)
            continue;

        try {
            handleClient(client);
        } catch (...) {
            // A failed request must not terminate
            // the control or audio worker.
        }

        close(client);
    }
}

void ControlServer::handleClient(int client)
{
    using Json = nlohmann::json;

    ucred credentials{};
    socklen_t length = sizeof(credentials);

    if (getsockopt(
            client,
            SOL_SOCKET,
            SO_PEERCRED,
            &credentials,
            &length) < 0 ||
        credentials.uid != geteuid())
    {
        return;
    }

    timeval timeout{2, 0};

    if (setsockopt(
            client, SOL_SOCKET, SO_RCVTIMEO,
            &timeout, sizeof(timeout)) < 0 ||
        setsockopt(
            client, SOL_SOCKET, SO_SNDTIMEO,
            &timeout, sizeof(timeout)) < 0)
    {
        return;
    }

    std::string request;
    char buffer[4096];

    while (running_) {
        const auto count = recv(
            client, buffer, sizeof(buffer), 0);

        if (count < 0 && errno == EINTR)
            continue;

        if (count <= 0)
            return;

        request.append(
            buffer, static_cast<std::size_t>(count));

        const auto newline = request.find('\n');

        if (request.size() > MaxRequestSize) {
            sendAll(client, Json({
                {"id", nullptr},
                {"error", {
                    {"message", "Request too large"}
                }}
            }).dump() + "\n");

            return;
        }

        if (newline == std::string::npos)
            continue;

        Json response;

        try {
            const auto parsed = Json::parse(
                request.substr(0, newline));

            response = dispatcher_.execute(parsed);

        } catch (const std::exception& error) {
            response = {
                {"id", nullptr},
                {"error", {
                    {"message", error.what()}
                }}
            };
        }

        sendAll(
            client,
            response.dump(
                -1, ' ', false,
                Json::error_handler_t::replace)
                + "\n");

        return;
    }
}

} // namespace cosmic_audio_fx
