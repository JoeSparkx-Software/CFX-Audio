// SPDX-License-Identifier: AGPL-3.0-or-later

#include "SettingsStore.h"

#include <cerrno>
#include <cstdlib>
#include <fstream>
#include <stdexcept>
#include <system_error>
#include <utility>
#include <vector>
#include <unistd.h>

namespace cosmic_audio_fx {

using Json = nlohmann::json;

namespace {

constexpr std::size_t MaxSettingsSize = 1024 * 1024;

std::system_error ioError(const char* message)
{
    return std::system_error(
        errno, std::generic_category(), message);
}

} // namespace

SettingsStore::SettingsStore(std::filesystem::path path)
    : path_(std::move(path))
{
    if (path_.empty())
        throw std::invalid_argument("Empty settings path");
}

std::filesystem::path SettingsStore::defaultPath()
{
    if (const char* config = std::getenv("XDG_CONFIG_HOME")) {
        const std::filesystem::path base(config);

        if (base.is_absolute())
            return base / "cosmic-audio-fx" / "settings.json";
    }

    if (const char* home = std::getenv("HOME")) {
        const std::filesystem::path base(home);

        if (base.is_absolute())
            return base / ".config" / "cosmic-audio-fx"
                        / "settings.json";
    }

    throw std::runtime_error(
        "Unable to determine configuration directory");
}

const std::filesystem::path& SettingsStore::path() const noexcept
{
    return path_;
}

std::optional<Json> SettingsStore::load() const
{
    if (!std::filesystem::exists(path_))
        return std::nullopt;

    std::ifstream input(path_, std::ios::binary);

    if (!input)
        throw std::runtime_error("Cannot open settings file");

    std::string data(MaxSettingsSize + 1, '\0');

    input.read(data.data(),
               static_cast<std::streamsize>(data.size()));

    if (input.bad())
        throw std::runtime_error("Cannot read settings file");

    data.resize(static_cast<std::size_t>(input.gcount()));

    if (data.size() > MaxSettingsSize)
        throw std::runtime_error("Settings file too large");

    const auto document = Json::parse(data);

    if (!document.is_object() ||
        !document.contains("version") ||
        !document.at("version").is_number_integer() ||
        document.at("version") != Version)
    {
        throw std::runtime_error(
            "Unsupported settings format version");
    }

    if (!document.contains("settings") ||
        !document.at("settings").is_object())
    {
        throw std::runtime_error("Invalid settings document");
    }

    return std::optional<Json>(std::in_place, document.at("settings"));
}

void SettingsStore::save(const Json& settings) const
{
    if (!settings.is_object())
        throw std::invalid_argument("Settings must be an object");

    const Json document = {
        {"version", Version},
        {"settings", settings}
    };

    const std::string data = document.dump(4) + "\n";

    if (data.size() > MaxSettingsSize)
        throw std::runtime_error("Settings file too large");

    if (!path_.parent_path().empty())
        std::filesystem::create_directories(path_.parent_path());

    const auto pattern = path_.string() + ".tmp.XXXXXX";

    std::vector<char> temporary(
        pattern.begin(), pattern.end());

    temporary.push_back('\0');

    int fd = ::mkstemp(temporary.data());

    if (fd < 0)
        throw ioError("Cannot create temporary settings file");

    try {
        std::size_t offset = 0;

        while (offset < data.size()) {
            const auto written = ::write(
                fd, data.data() + offset, data.size() - offset);

            if (written < 0 && errno == EINTR)
                continue;

            if (written < 0)
                throw ioError("Cannot write settings file");

            if (written == 0)
                throw std::runtime_error("Incomplete settings write");

            offset += static_cast<std::size_t>(written);
        }

        if (::fsync(fd) != 0)
            throw ioError("Cannot flush settings file");

        const int closeResult = ::close(fd);
        fd = -1;

        if (closeResult != 0)
            throw ioError("Cannot close settings file");

        std::filesystem::rename(temporary.data(), path_);

    } catch (...) {
        if (fd >= 0)
            ::close(fd);

        ::unlink(temporary.data());
        throw;
    }
}

} // namespace cosmic_audio_fx
