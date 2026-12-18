# Linux port — CMake build system for FxSound
# Windows .jucer/.vcxproj/.sln are untouched. This file is Linux-only.
cmake_minimum_required(VERSION 3.24)
project(CosmicAudioFXNative VERSION 0.1.0 LANGUAGES C CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_EXPORT_COMPILE_COMMANDS ON)
set(CMAKE_POSITION_INDEPENDENT_CODE ON)

get_filename_component(REPO_ROOT "${CMAKE_CURRENT_SOURCE_DIR}/.." ABSOLUTE)

option(FXSOUND_LINUX_WERROR "Warnings-as-errors for new Linux files" ON)

# ---- DfxDsp (static, JUCE-free) ----
# Core DSP + ptutil, excluding Win32-only harness and WinMM file-play path.
# Matches DfxDsp.vcxproj ClCompile list (108 files): Filt, DspUtil/*/*, ptechDsp .c
# 3-level, ptComSftDfx .c. Recursive glob to avoid missing subdirs.
file(GLOB_RECURSE DFXDSP_CORE
  ${REPO_ROOT}/dsp/DfxDsp.cpp ${REPO_ROOT}/dsp/DfxDspPrivate.cpp ${REPO_ROOT}/dsp/DfxDspPreset.cpp ${REPO_ROOT}/dsp/DfxDspEq.cpp ${REPO_ROOT}/dsp/DfxDspRegistry.cpp
  ${REPO_ROOT}/dsp/ptutil/VALS/*.cpp ${REPO_ROOT}/dsp/ptutil/PRELST/*.cpp ${REPO_ROOT}/dsp/ptutil/dfxp/*.cpp
  ${REPO_ROOT}/dsp/ptutil/dfxSharedUtil/*.cpp ${REPO_ROOT}/dsp/ptutil/COM/*.cpp
  ${REPO_ROOT}/dsp/ptutil/pstr/*.cpp ${REPO_ROOT}/dsp/ptutil/ptime/*.cpp
  ${REPO_ROOT}/dsp/ptutil/realSample/*.cpp ${REPO_ROOT}/dsp/ptutil/Qnt/*.cpp
  ${REPO_ROOT}/dsp/ptutil/SOS/*.cpp ${REPO_ROOT}/dsp/ptutil/Filt/*.cpp
  ${REPO_ROOT}/dsp/ptutil/DspUtil/*.cpp ${REPO_ROOT}/dsp/ptutil/DspUtil/*/*.cpp
  ${REPO_ROOT}/dsp/ptComSftDfx/*.cpp ${REPO_ROOT}/dsp/ptComSftDfx/*.c
  ${REPO_ROOT}/dsp/ptutil/PWAV/PwavConvert.cpp ${REPO_ROOT}/dsp/ptutil/PWAV/PwavUtil.cpp
  ${REPO_ROOT}/dsp/ptechDsp/Aural/Aural032/Auralp32.c ${REPO_ROOT}/dsp/ptechDsp/Aural/Aural0/Auralp.c
  ${REPO_ROOT}/dsp/ptechDsp/Dly32/Dly832/dly8p32.c ${REPO_ROOT}/dsp/ptechDsp/Dly8/Dly8p.c
  ${REPO_ROOT}/dsp/ptechDsp/Lex/Lex16/Lex16.c ${REPO_ROOT}/dsp/ptechDsp/Lex/Lex32/Lex32.c
  ${REPO_ROOT}/dsp/ptechDsp/Maximizer/Maxi16/Maxi16.c ${REPO_ROOT}/dsp/ptechDsp/Maximizer/Maxi32/Maxi32.c
  ${REPO_ROOT}/dsp/ptechDsp/Peq/Peq832/peq8p32.c ${REPO_ROOT}/dsp/ptechDsp/Peq/Peq8/peq8p.c
  ${REPO_ROOT}/dsp/ptechDsp/Play/Play16/Play16.c ${REPO_ROOT}/dsp/ptechDsp/Play/Play32/Play32.c
  ${REPO_ROOT}/dsp/ptechDsp/wide/Wide16/Wide16.c ${REPO_ROOT}/dsp/ptechDsp/wide/Wide32/Wide32.c
)

add_library(DfxDsp STATIC ${DFXDSP_CORE})
target_include_directories(DfxDsp PUBLIC
  ${REPO_ROOT}/dsp/ptutil/include ${REPO_ROOT}/dsp/include ${REPO_ROOT}/dsp ${REPO_ROOT}/audiopassthru/include
  ${REPO_ROOT}/dsp/ptutil/VALS ${REPO_ROOT}/dsp/ptutil/PRELST ${REPO_ROOT}/dsp/ptutil/PWAV ${REPO_ROOT}/dsp/ptutil/dfxp
)
# compat/ ONLY for DfxDsp/ptutil (never PipeWire). No force-include.
target_include_directories(DfxDsp PRIVATE ${CMAKE_CURRENT_SOURCE_DIR}/compat)
target_compile_definitions(DfxDsp PRIVATE DSPSOFT_TARGET PT_NON_MFC PT_DSP_BUILD=2)
target_compile_options(DfxDsp PRIVATE -O2 -ffp-contract=off -fno-strict-aliasing -fwrapv)

# ---- AudioPassthruCore (static, no WASAPI, no PipeWire) ----
file(GLOB AP_CORE
  ${REPO_ROOT}/audiopassthru/src/MRY/*.cpp ${REPO_ROOT}/audiopassthru/src/MTH/*.cpp
  ${REPO_ROOT}/audiopassthru/src/pstr/*.cpp ${REPO_ROOT}/audiopassthru/src/ptime/*.cpp
  ${REPO_ROOT}/audiopassthru/src/SLOUT/*.cpp
)
add_library(AudioPassthruCore STATIC ${AP_CORE}
  ${CMAKE_CURRENT_SOURCE_DIR}/registry_posix.cpp
  ${CMAKE_CURRENT_SOURCE_DIR}/dsp_registry_posix.cpp
  ${CMAKE_CURRENT_SOURCE_DIR}/os_posix.cpp
  ${CMAKE_CURRENT_SOURCE_DIR}/file_reg_posix.cpp
)
target_include_directories(AudioPassthruCore PUBLIC
  ${REPO_ROOT}/audiopassthru/include ${REPO_ROOT}/dsp/include ${CMAKE_CURRENT_SOURCE_DIR}
)
target_include_directories(AudioPassthruCore PRIVATE ${CMAKE_CURRENT_SOURCE_DIR}/compat)
target_link_libraries(AudioPassthruCore PUBLIC DfxDsp)

# ---- AudioPassthruPW (PipeWire backend) ----
add_library(AudioPassthruPW STATIC
  ${CMAKE_CURRENT_SOURCE_DIR}/sndDevices_pw.cpp
)
target_include_directories(AudioPassthruPW PUBLIC
  ${CMAKE_CURRENT_SOURCE_DIR} ${REPO_ROOT}/audiopassthru/include ${REPO_ROOT}/dsp/include
)
find_package(PkgConfig QUIET)
if(PkgConfig_FOUND OR PKG_CONFIG_FOUND)
  pkg_check_modules(PIPEWIRE QUIET libpipewire-0.3)
  pkg_check_modules(SYSTEMD QUIET libsystemd)
  if(PIPEWIRE_FOUND)
    target_include_directories(AudioPassthruPW PRIVATE ${PIPEWIRE_INCLUDE_DIRS})
    target_compile_options(AudioPassthruPW PRIVATE ${PIPEWIRE_CFLAGS_OTHER})
    target_link_libraries(AudioPassthruPW PUBLIC ${PIPEWIRE_LIBRARIES})
  endif()
  find_package(Threads REQUIRED)
  target_link_libraries(AudioPassthruPW PUBLIC Threads::Threads)
endif()

if(FXSOUND_LINUX_WERROR)
  target_compile_options(AudioPassthruPW PRIVATE -Wall -Wextra -Werror)
endif()
target_compile_options(AudioPassthruCore PRIVATE -Wall -Wextra)
target_compile_options(DfxDsp PRIVATE -Wall -Wextra)

# Cosmic Audio FX native DSP smoke test
add_executable(cafx_dsp_smoke
    ${REPO_ROOT}/tests/native/dsp_smoke.cpp
)

target_link_libraries(cafx_dsp_smoke PRIVATE
    DfxDsp
    AudioPassthruCore
)

# Native engine automated tests
enable_testing()

add_test(
    NAME dsp_smoke
    COMMAND cafx_dsp_smoke
)

set_tests_properties(dsp_smoke PROPERTIES
    TIMEOUT 30
)

# Cosmic Audio FX native engine
add_library(CosmicAudioEngine STATIC
    ${REPO_ROOT}/native/engine/CosmicAudioEngine.cpp
    ${REPO_ROOT}/native/engine/PresetCatalog.cpp
)

target_include_directories(CosmicAudioEngine PUBLIC
    ${REPO_ROOT}/native/include
)

target_link_libraries(CosmicAudioEngine PUBLIC
    "$<LINK_GROUP:RESCAN,AudioPassthruCore,DfxDsp>"
    Threads::Threads
)

target_compile_options(CosmicAudioEngine PRIVATE
    -Wall -Wextra -Werror
)

# Cosmic Audio FX engine integration test
add_executable(cafx_engine_smoke
    ${REPO_ROOT}/tests/native/engine_smoke.cpp
)

target_link_libraries(cafx_engine_smoke PRIVATE
    CosmicAudioEngine
)

target_compile_options(cafx_engine_smoke PRIVATE
    -Wall -Wextra -Werror
)

add_test(
    NAME engine_smoke
    COMMAND cafx_engine_smoke
        ${REPO_ROOT}/assets/presets/factory/1.fac
)

set_tests_properties(engine_smoke PROPERTIES
    TIMEOUT 30
)

# Live PipeWire lifecycle diagnostic
add_executable(cafx_pw_diagnostic
    ${REPO_ROOT}/tests/native/pw_diagnostic.cpp
)

target_link_libraries(cafx_pw_diagnostic PRIVATE
    AudioPassthruPW
    Threads::Threads
)

target_compile_options(cafx_pw_diagnostic PRIVATE
    -Wall -Wextra -Werror
)

# Cosmic Audio FX live audio runner
add_executable(cafx_audio_runner
    ${REPO_ROOT}/native/tools/audio_runner.cpp
)

target_link_libraries(cafx_audio_runner PRIVATE
    CosmicAudioEngine
    AudioPassthruPW
    Threads::Threads
)

target_compile_options(cafx_audio_runner PRIVATE
    -Wall -Wextra -Werror
)

# Factory preset discovery and loading test
add_executable(cafx_preset_smoke
    ${REPO_ROOT}/tests/native/preset_smoke.cpp
)

target_link_libraries(cafx_preset_smoke PRIVATE
    CosmicAudioEngine
)

target_compile_options(cafx_preset_smoke PRIVATE
    -Wall -Wextra -Werror
)

add_test(
    NAME preset_smoke
    COMMAND cafx_preset_smoke
        ${REPO_ROOT}/assets/presets/factory
)

set_tests_properties(preset_smoke PROPERTIES
    TIMEOUT 30
)

# Shared application control layer
find_package(nlohmann_json 3.11 REQUIRED)

add_library(CosmicAudioControl STATIC
    ${REPO_ROOT}/native/control/CommandDispatcher.cpp
)

target_include_directories(CosmicAudioControl PUBLIC
    ${REPO_ROOT}/native/include
)

target_link_libraries(CosmicAudioControl PUBLIC
    CosmicAudioEngine
    nlohmann_json::nlohmann_json
)

target_compile_options(CosmicAudioControl PRIVATE
    -Wall -Wextra -Werror
)

# Shared control interface tests
add_executable(cafx_control_smoke
    ${REPO_ROOT}/tests/native/control_smoke.cpp
)

target_link_libraries(cafx_control_smoke PRIVATE
    CosmicAudioControl
)

target_compile_options(cafx_control_smoke PRIVATE
    -Wall -Wextra -Werror
)

add_test(
    NAME control_smoke
    COMMAND cafx_control_smoke
        ${REPO_ROOT}/assets/presets/factory
)

set_tests_properties(control_smoke PROPERTIES
    TIMEOUT 30
)

# Local Unix socket control transport
target_sources(CosmicAudioControl PRIVATE
    ${REPO_ROOT}/native/control/ControlServer.cpp
)

target_link_libraries(CosmicAudioControl PRIVATE
    Threads::Threads
)

target_link_libraries(cafx_audio_runner PRIVATE
    CosmicAudioControl
)

set(CAFX_FACTORY_PRESET_DIR
    "${REPO_ROOT}/assets/presets/factory"
    CACHE PATH "Runtime factory preset directory"
)

target_compile_definitions(cafx_audio_runner PRIVATE
    CAFX_FACTORY_PRESET_DIR="${CAFX_FACTORY_PRESET_DIR}"
)

# Automated local IPC integration tests
add_executable(cafx_ipc_smoke
    ${REPO_ROOT}/tests/native/ipc_smoke.cpp
)

target_link_libraries(cafx_ipc_smoke PRIVATE
    CosmicAudioControl
    Threads::Threads
)

target_compile_options(cafx_ipc_smoke PRIVATE
    -Wall -Wextra -Werror
)

add_test(
    NAME ipc_smoke
    COMMAND bash
        ${REPO_ROOT}/tests/native/run_ipc_test.sh
        $<TARGET_FILE:cafx_ipc_smoke>
        ${REPO_ROOT}/assets/presets/factory
)

set_tests_properties(ipc_smoke PROPERTIES
    TIMEOUT 30
)

# Lightweight command-line client
add_executable(cosmic-audio-fx
    ${REPO_ROOT}/native/tools/cafx_cli.cpp
)

target_link_libraries(cosmic-audio-fx PRIVATE
    nlohmann_json::nlohmann_json
)

target_compile_options(cosmic-audio-fx PRIVATE
    -Wall -Wextra -Werror
)

# Command-line argument validation
add_test(
    NAME cli_smoke
    COMMAND bash
        ${REPO_ROOT}/tests/native/run_ipc_test.sh
        bash
        ${REPO_ROOT}/tests/native/cli_smoke.sh
        $<TARGET_FILE:cosmic-audio-fx>
)

set_tests_properties(cli_smoke PROPERTIES
    TIMEOUT 30
)

# Writable equalizer controls
add_executable(cafx_eq_smoke
    ${REPO_ROOT}/tests/native/eq_smoke.cpp
)

target_link_libraries(cafx_eq_smoke PRIVATE
    CosmicAudioEngine
)

target_compile_options(cafx_eq_smoke PRIVATE
    -Wall -Wextra -Werror
)

add_test(
    NAME eq_smoke
    COMMAND bash
        ${REPO_ROOT}/tests/native/run_ipc_test.sh
        $<TARGET_FILE:cafx_eq_smoke>
        ${REPO_ROOT}/assets/presets/factory/1.fac
)

set_tests_properties(eq_smoke PROPERTIES
    TIMEOUT 30
)

# Independent native spectrum analyzer
add_library(CosmicSpectrum STATIC
    ${REPO_ROOT}/native/engine/SpectrumAnalyzer.cpp
)

target_include_directories(CosmicSpectrum PUBLIC
    ${REPO_ROOT}/native/include
)

target_compile_options(CosmicSpectrum PRIVATE
    -Wall -Wextra -Werror
)

add_executable(cafx_spectrum_smoke
    ${REPO_ROOT}/tests/native/spectrum_smoke.cpp
)

target_link_libraries(cafx_spectrum_smoke PRIVATE
    CosmicSpectrum
)

target_compile_options(cafx_spectrum_smoke PRIVATE
    -Wall -Wextra -Werror
)

add_test(
    NAME spectrum_smoke
    COMMAND cafx_spectrum_smoke
)

set_tests_properties(spectrum_smoke PROPERTIES
    TIMEOUT 30
)

# Background spectrum analysis worker
target_sources(CosmicSpectrum PRIVATE
    ${REPO_ROOT}/native/engine/SpectrumWorker.cpp
)

target_link_libraries(CosmicSpectrum PUBLIC
    Threads::Threads
)

target_link_libraries(CosmicAudioEngine PUBLIC
    CosmicSpectrum
)

# Persistent application settings
target_sources(CosmicAudioControl PRIVATE
    ${REPO_ROOT}/native/control/SettingsStore.cpp
)

add_executable(cafx_settings_smoke
    ${REPO_ROOT}/tests/native/settings_smoke.cpp
)

target_link_libraries(cafx_settings_smoke PRIVATE
    CosmicAudioControl
)

target_compile_options(cafx_settings_smoke PRIVATE
    -Wall -Wextra -Werror
)

add_test(
    NAME settings_smoke
    COMMAND cafx_settings_smoke
)

set_tests_properties(settings_smoke PROPERTIES
    TIMEOUT 30
)


# Cosmic Audio FX native installation
include(GNUInstallDirs)

install(TARGETS cafx_audio_runner
    RUNTIME DESTINATION
        "${CMAKE_INSTALL_LIBEXECDIR}/cosmic-audio-fx"
)

install(PROGRAMS $<TARGET_FILE:cosmic-audio-fx>
    DESTINATION "${CMAKE_INSTALL_BINDIR}"
    RENAME cosmic-audio-fx-cli
)

install(DIRECTORY "${REPO_ROOT}/assets/presets/factory/"
    DESTINATION
        "${CMAKE_INSTALL_DATADIR}/cosmic-audio-fx/presets/factory"
    FILES_MATCHING
        PATTERN "*.fac"
        PATTERN "*.usr"
)

# Legacy string memory-safety regression tests
add_executable(cafx_pstr_smoke
    ${REPO_ROOT}/tests/native/pstr_smoke.cpp
)

target_include_directories(cafx_pstr_smoke PRIVATE
    ${CMAKE_CURRENT_SOURCE_DIR}/compat
)

target_link_libraries(cafx_pstr_smoke PRIVATE
    "$<LINK_GROUP:RESCAN,AudioPassthruCore,DfxDsp>"
)

add_test(
    NAME pstr_smoke
    COMMAND cafx_pstr_smoke
)

set_tests_properties(pstr_smoke PROPERTIES
    TIMEOUT 30
)
