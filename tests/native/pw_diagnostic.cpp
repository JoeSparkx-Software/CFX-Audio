// SPDX-License-Identifier: AGPL-3.0-or-later

#include "sndDevices_pw.h"

#include <chrono>
#include <iostream>
#include <thread>

namespace pw = fxsound_linux;

int main()
{
    using namespace std::chrono_literals;

    pw::pwSetVerbose(true);

    constexpr int cycles = 3;

    for (int cycle = 1; cycle <= cycles; ++cycle) {
        std::cout << "\n=== PipeWire cycle "
                  << cycle << "/" << cycles
                  << " ===\n";

        std::cout << "Starting backend...\n";

        if (!pw::pwStartup("", 0)) {
            std::cerr << "[FAIL] Startup failed\n";
            return 1;
        }

        struct ShutdownGuard {
            ~ShutdownGuard() {
                pw::pwShutdown("");
            }
        } shutdownGuard;

        std::cout << "[PASS] Startup succeeded\n";

        bool ready = false;

        for (int attempt = 0; attempt < 100; ++attempt) {
            if (pw::pwConnectedAndSinkReady()) {
                ready = true;
                break;
            }

            std::this_thread::sleep_for(100ms);
        }

        if (!ready) {
            std::cerr << "[FAIL] Streams not ready\n";
            return 2;
        }

        std::cout << "[PASS] Both streams ready\n";

        const auto devices = pw::pwListSinks();

        std::cout << "\nAvailable outputs: "
                  << devices.size() << '\n';

        for (const auto& device : devices) {
            std::cout << "  " << device.description
                      << (device.isDefault ? " [DEFAULT]" : "")
                      << "\n    " << device.nodeName
                      << '\n';
        }

        std::cout << "\nSelected output: "
                  << pw::pwGetSelectedOutput() << '\n';

        const auto drift = pw::pwDrift();

        std::cout << "Underruns:   " << drift.underruns << '\n';
        std::cout << "Overruns:    " << drift.overruns << '\n';
        std::cout << "Corrections: " << drift.corrections << '\n';

        std::cout << "Shutting down backend...\n";
    }

    if (pw::pwConnectedAndSinkReady()) {
        std::cerr << "[FAIL] Backend still ready after shutdown\n";
        return 3;
    }

    std::cout << "\n[PASS] All lifecycle cycles completed\n";

    return 0;
}
