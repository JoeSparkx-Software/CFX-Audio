#include <pipewire/pipewire.h>
#include <chrono>
#include <iostream>
#include <thread>

int main()
{
    pw_init(nullptr, nullptr);

    for (int i = 0; i < 3; ++i) {
        std::cout << "Context cycle "
                  << i + 1 << "/3" << std::endl;

        auto* loop = pw_thread_loop_new(
            "pw-leak-probe", nullptr);

        if (!loop) {
            pw_deinit();
            return 1;
        }

        if (pw_thread_loop_start(loop) < 0) {
            pw_thread_loop_destroy(loop);
            pw_deinit();
            return 2;
        }

        pw_thread_loop_lock(loop);

        auto* context = pw_context_new(
            pw_thread_loop_get_loop(loop),
            nullptr, 0);

        auto* core = context
            ? pw_context_connect(context, nullptr, 0)
            : nullptr;

        pw_thread_loop_unlock(loop);

        std::this_thread::sleep_for(
            std::chrono::milliseconds(250));

        pw_thread_loop_stop(loop);

        if (core)
            pw_core_disconnect(core);

        if (context)
            pw_context_destroy(context);

        pw_thread_loop_destroy(loop);

        if (!core) {
            pw_deinit();
            return 3;
        }

        std::cout << "Context destroyed" << std::endl;
    }

    pw_deinit();

    std::cout << "All cycles complete" << std::endl;

    return 0;
}
