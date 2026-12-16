# PipeWire sanitizer observations

## Environment

- PipeWire 1.6.11
- GCC 15.2.0
- Pop!_OS / COSMIC
- AddressSanitizer
- UndefinedBehaviorSanitizer
- LeakSanitizer

## Results

Three consecutive startup and shutdown cycles:

| Configuration | Reported leaked bytes |
|---|---:|
| Original backend | 12252 |
| Shared-context backend | 11031 |
| Standalone PipeWire context probe | 11031 |
| Standalone probe with PIPEWIRE_DLCLOSE=false | 0 |

The standalone probe contains no Cosmic Audio FX or FxSound
code and reproduces the same allocation count and byte count.

This indicates that the reported allocations are associated
with PipeWire or its dynamically loaded dependencies.

Disabling module unloading eliminates the reported leaks
in the standalone probe, but does not establish that all
allocations have been freed.

For diagnostic testing, use:

    PIPEWIRE_DLCLOSE=false
    ASAN_OPTIONS=detect_leaks=1:halt_on_error=1
    UBSAN_OPTIONS=print_stacktrace=1:halt_on_error=1

Do not disable leak detection globally or apply this environment
setting to production builds without further investigation.
