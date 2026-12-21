/*
FxSound Linux port — linux/sndDevices_pw.cpp (Phase 7 real implementation)
Worker mode (RT_AUDIT=NOT_RT_SAFE): capture -> ring -> worker(processAudio) -> ring -> playback.
PipeWire replacement for the WASAPI sndDevices layer + fxvad virtual driver:

  fxvad.sys            -> null sink support.null-audio-sink (adapter factory), node.name=fxsound_audio_enhancer,
                          node.description="FxSound Audio Enhancer", media.class=Audio/Sink,
                          audio.position=[FL,FR], object.linger=false, node.pause-on-idle=false,
                          session.suspend-timeout-seconds=0, monitor.channel-volumes=false.
  IMMDeviceEnumerator  -> pw_registry listener on Audio/Sink nodes (cache + change flag).
  WASAPI loopback      -> capture pw_stream stream.capture.sink=true, target=fxsound*.monitor.
  IAudioRenderClient   -> playback pw_stream target=<real node.name>, node.dont-reconnect +
                          node.dont-fallback (device gone => silence + wait, per plan §4).
  SetDefaultEndpoint   -> default metadata default.configured.audio.sink, fallback wpctl.
  Volume               -> Synchronise the selected physical sink and CFX controls only
                          while CFX is the default sink. Adopt physical volume first.
                          The monitor is pre-volume; playback applies no second gain.
  previous_sink        -> XDG_STATE_HOME/fxsound/previous_sink; restore only if the current
                          default is still fxsound; crash: non-lingering sink vanishes and
                          WirePlumber falls back (linger=false semantics confirmed in spike).

DSP runs outside (worker in linux/AudioPassthru_linux.cpp) over the exported SPSC ring
accessors (pwCaptureRead/pwPlaybackWrite). F32 interleaved 48k/2ch both streams.
This file is JUCE-free and never includes compat/ (see DECISIONS). Windows never compiles
the __linux__ body.
*/
#include "sndDevices_pw.h"

#ifdef __linux__
#include <pipewire/pipewire.h>
#include <pipewire/extensions/metadata.h>
#include <spa/param/audio/format-utils.h>
#include <spa/param/props.h>
#include <spa/param/route.h>
#include <spa/utils/result.h>
#include <spa/utils/json.h>
#include <algorithm>
#include <optional>
#include <atomic>
#include <cmath>
#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <filesystem>
#include <fcntl.h>
#include <map>
#include <string>
#include <thread>
#include <unistd.h>
#include <vector>
#include <sys/wait.h>

namespace fxsound_linux {
namespace {

constexpr const char* kFxNodeName = "cfx_audio";
constexpr const char* kFxDescription = "CFX Audio";
constexpr size_t kMaxQ = 8192, kCh = 2;

bool g_verbose = false;
struct AtomicPwDrift {
  std::atomic<uint64_t> underruns{0};
  std::atomic<uint64_t> overruns{0};
  std::atomic<uint64_t> corrections{0};
};

AtomicPwDrift g_drift;

// ---- SPSC rings: capture RT thread produces, DSP worker consumes;
//      DSP worker produces, playback RT thread consumes. ----
std::vector<float> g_capRing, g_playRing;
std::atomic<size_t> g_capW{0}, g_capR{0}, g_playW{0}, g_playR{0};
std::atomic<bool> g_muted{false};

// Reported virtual volume; playback uses the physical sink for listening gain.
// The mute gate stays closed until routing and volume are synchronised.
static_assert(std::atomic<float>::is_always_lock_free);

std::atomic<float> g_volumeLeft{0.0f};
std::atomic<float> g_volumeRight{0.0f};
std::atomic<bool> g_volumeMute{true};

// Accessed only by the playback callback.
float g_currentGainLeft = 0.0f;
float g_currentGainRight = 0.0f;
std::atomic<bool> g_capFlushRequested{false};
std::atomic<bool> g_playFlushRequested{false};

// Only call when all audio producers and consumers are stopped.
void resetAudioRuntimeState() {
  g_capW.store(0, std::memory_order_relaxed);
  g_capR.store(0, std::memory_order_relaxed);
  g_playW.store(0, std::memory_order_relaxed);
  g_playR.store(0, std::memory_order_relaxed);

  g_muted.store(false, std::memory_order_relaxed);

  g_volumeLeft.store(0.0f, std::memory_order_relaxed);
  g_volumeRight.store(0.0f, std::memory_order_relaxed);
  g_volumeMute.store(true, std::memory_order_relaxed);

  g_currentGainLeft = 0.0f;
  g_currentGainRight = 0.0f;
  g_capFlushRequested.store(false, std::memory_order_relaxed);
  g_playFlushRequested.store(false, std::memory_order_relaxed);

  g_drift.underruns.store(0, std::memory_order_relaxed);
  g_drift.overruns.store(0, std::memory_order_relaxed);
  g_drift.corrections.store(0, std::memory_order_relaxed);
}

size_t ring_push(std::vector<float>& ring, std::atomic<size_t>& w, std::atomic<size_t>& r,
                 const float* src, size_t frames) {
  const size_t cap = ring.size() / kCh;
  if (cap == 0) return 0;
  size_t wpos = w.load(std::memory_order_relaxed);
  size_t rpos = r.load(std::memory_order_acquire);
  if (wpos < rpos) {
    w.store(rpos, std::memory_order_release);
    wpos = rpos;
  }
  size_t avail = wpos - rpos;
  if (avail >= cap) return 0;
  size_t space = cap - avail;
  size_t n = std::min(frames, space);
  if (n == 0) return 0;

  size_t idx = wpos % cap;
  size_t first = std::min(n, cap - idx);
  size_t second = n - first;
  if (first > 0) {
    std::memcpy(&ring[idx * kCh], src, first * kCh * sizeof(float));
  }
  if (second > 0) {
    std::memcpy(&ring[0], src + first * kCh, second * kCh * sizeof(float));
  }
  w.store(wpos + n, std::memory_order_release);
  return n;
}

size_t ring_pop(std::vector<float>& ring, std::atomic<size_t>& w, std::atomic<size_t>& r,
                float* dst, size_t maxFrames) {
  const size_t cap = ring.size() / kCh;
  if (cap == 0) return 0;
  size_t wpos = w.load(std::memory_order_acquire);
  size_t rpos = r.load(std::memory_order_relaxed);
  if (wpos <= rpos) return 0;
  size_t avail = wpos - rpos;
  if (avail > cap) {
    r.store(wpos, std::memory_order_release);
    return 0;
  }
  size_t n = std::min(maxFrames, avail);
  if (n == 0) return 0;

  size_t idx = rpos % cap;
  size_t first = std::min(n, cap - idx);
  size_t second = n - first;
  if (first > 0) {
    std::memcpy(dst, &ring[idx * kCh], first * kCh * sizeof(float));
  }
  if (second > 0) {
    std::memcpy(dst + first * kCh, &ring[0], second * kCh * sizeof(float));
  }
  r.store(rpos + n, std::memory_order_release);
  return n;
}

std::string stateFilePath() {
  const char* xdg = std::getenv("XDG_STATE_HOME");
  std::string base = (xdg && *xdg) ? std::string(xdg)
                                   : std::string(std::getenv("HOME") ? std::getenv("HOME") : "/tmp") + "/.local/state";
  return base + "/cfx-audio/previous_sink";
}

std::string readPrevSinkFile() {
  FILE* f = fopen(stateFilePath().c_str(), "r");
  if (!f) return "";
  char buf[512] = {0};
  size_t n = fread(buf, 1, sizeof(buf) - 1, f);
  fclose(f);
  while (n && (buf[n - 1] == '\n' || buf[n - 1] == '\r' || buf[n - 1] == ' ')) buf[--n] = 0;
  return std::string(buf, n);
}

void writePrevSinkFile(const std::string& name) {
  std::string p = stateFilePath();
  std::error_code ec;
  std::filesystem::create_directories(std::filesystem::path(p).parent_path(), ec);
  FILE* f = fopen(p.c_str(), "w");
  if (f) { fprintf(f, "%s\n", name.c_str()); fclose(f); }
}

// Extract {"name": "..."} using the compatible PipeWire SPA JSON API.
std::string jsonNameValue(const char* json) {
  if (!json) return "";

  struct spa_json root;
  struct spa_json it[2];

  spa_json_init(&root, json, strlen(json));

  if (spa_json_enter_object(&root, &it[0]) <= 0)
    return "";
  char key[64], out[512];
  while (spa_json_get_string(&it[0], key, sizeof(key)) > 0) {
    const char* value;
    int len;
    if ((len = spa_json_next(&it[0], &value)) <= 0) break;
    if (strcmp(key, "name") == 0) {
      if (spa_json_parse_stringn(value, len, out, (int)sizeof(out)) > 0)
        return std::string(out);
    }
  }
  return "";
}

struct SinkInfo {
  std::string nodeName;
  std::string description;
  uint32_t nodeId = 0;
  uint32_t deviceId = SPA_ID_INVALID;
  int32_t profileDevice = -1;
  bool isVirtual = false;
};

// All volume negotiation runs on the PipeWire control loop, never its RT callback.
struct SinkVolume {
  std::vector<float> channels;
  bool muted = true;
  bool muteKnown = false;
  bool known() const { return !channels.empty() && muteKnown; }
};

bool sameVolume(const SinkVolume& a, const SinkVolume& b) {
  if (!a.known() || !b.known() || a.muted != b.muted ||
      a.channels.size() != b.channels.size()) return false;
  for (size_t i = 0; i < a.channels.size(); ++i)
    if (std::abs(a.channels[i] - b.channels[i]) >
        0.000001f * std::max(1.0f, std::max(a.channels[i], b.channels[i])))
      return false;
  return true;
}

float peakVolume(const SinkVolume& state) {
  return state.channels.empty() ? 0.0f :
      *std::max_element(state.channels.begin(), state.channels.end());
}

// Keep a device's channel count. For non-stereo sinks preserve the existing
// channel ratios when changing its master volume.
SinkVolume projectVolume(const SinkVolume& source, const SinkVolume& destination) {
  SinkVolume result = destination;
  result.muted = source.muted;
  result.muteKnown = source.muteKnown;
  if (source.channels.size() == destination.channels.size()) {
    result.channels = source.channels;
  } else if (destination.channels.size() == 2) {
    result.channels.assign(2, peakVolume(source));
  } else {
    const float oldPeak = peakVolume(destination);
    const float newPeak = peakVolume(source);
    for (auto& v : result.channels)
      v = oldPeak > 0.0f ? v / oldPeak * newPeak : newPeak;
  }
  return result;
}

struct PwState {
  bool libraryInitialised = false;
  bool loopStarted = false;
  bool startupComplete = false;
  bool volumeMirrorEnabled = false;

  pw_thread_loop* loop = nullptr;
  pw_context* ctx = nullptr;
  pw_core* core = nullptr;
  pw_registry* reg = nullptr;
  pw_proxy* regProxy = nullptr;
  struct spa_hook regListener{};
  struct spa_hook coreListener{};
  pw_metadata* meta = nullptr;
  pw_proxy* metaProxy = nullptr;
  struct spa_hook metaListener{};

  pw_proxy* sinkProxy = nullptr;      // fxsound node proxy
  pw_node* fxNode = nullptr;
  struct spa_hook fxNodeListener{};
  pw_node* realNode = nullptr;        // current real output node
  struct spa_hook realNodeListener{};
  pw_device* realDevice = nullptr;
  struct spa_hook realDeviceListener{};
  uint32_t realDeviceId = SPA_ID_INVALID;
  int32_t profileDevice = -1;
  int32_t routeIndex = -1;
  int routeDiscoverySeq = -1;
  int volumeWriteSeq = -1;
  bool routeDiscoveryComplete = true;
  bool routeSubscribed = false;
  bool realNodeInfoSeen = false;
  SinkVolume nodeVolume;
  std::string realNodeName;
  std::string previousOutputName;

  pw_stream* capStream = nullptr;
  pw_stream* playStream = nullptr;
  struct spa_hook capListener{};
  struct spa_hook playListener{};

  std::map<uint32_t, SinkInfo> sinks;  // registry cache, loop-locked
  uint32_t fxsoundNodeId = 0;
  std::string defaultSinkName;         // effective default (metadata default.audio.sink)
  std::string prevSink;                // recorded previous default

  std::atomic<bool> coreConnected{false};
  std::atomic<bool> streamError{false};
  std::atomic<bool> shuttingDown{false};

  SinkVolume fxVolume;
  SinkVolume realVolume;
  std::optional<SinkVolume> pendingFx;
  std::optional<SinkVolume> pendingReal;
  std::optional<SinkVolume> sentFxRequest;

  // atomics block copy assignment; clear by hand
  void reset() {
    libraryInitialised = false;
    loopStarted = false;
    startupComplete = false;
    volumeMirrorEnabled = false;

    loop = nullptr;
    ctx = nullptr;
    core = nullptr;
    reg = nullptr; regProxy = nullptr;
    meta = nullptr; metaProxy = nullptr;
    sinkProxy = nullptr; fxNode = nullptr; realNode = nullptr;
    realDevice = nullptr;
    realDeviceId = SPA_ID_INVALID;
    profileDevice = routeIndex = -1;
    routeDiscoverySeq = -1;
    volumeWriteSeq = -1;
    routeDiscoveryComplete = true;
    routeSubscribed = false;
    realNodeInfoSeen = false;
    nodeVolume = {};
    capStream = playStream = nullptr;
    sinks.clear(); fxsoundNodeId = 0;
    defaultSinkName.clear(); prevSink.clear(); realNodeName.clear();
    previousOutputName.clear();
    coreConnected.store(false); streamError.store(false); shuttingDown.store(false);
    fxVolume = {};
    realVolume = {};
    pendingFx.reset();
    pendingReal.reset();
    sentFxRequest.reset();
  }
};

PwState g;
static PwDeviceCb g_cb;
void destroyStreams();
bool makePlaybackStream();
bool setDefaultMeta(const std::string& nodeName);
void updateVolumeRouting();
void bindRealVolume();
void clearRealVolume();
void finishRouteDiscovery(int seq);
void finishPhysicalWrite(int seq);

void flushBuffersInternal() {
  g_capFlushRequested.store(true, std::memory_order_release);
  g_playFlushRequested.store(true, std::memory_order_release);
}

void consumeFlushRequest(
    std::atomic<bool>& requested,
    std::atomic<size_t>& writeCursor,
    std::atomic<size_t>& readCursor) {
  if (requested.exchange(false, std::memory_order_acq_rel)) {
    readCursor.store(
        writeCursor.load(std::memory_order_acquire),
        std::memory_order_release);
  }
}

SinkInfo* findSinkByNodeName(const std::string& name) {
  for (auto& entry : g.sinks)
    if (entry.second.nodeName == name) return &entry.second;
  return nullptr;
}

// Called with the PipeWire loop already locked.
bool recoverDisconnectedOutput() {
  const auto disconnected = g.realNodeName;

  const std::string candidates[] = {
      g.previousOutputName,
      g.prevSink,
      g.defaultSinkName
  };

  for (const auto& candidate : candidates) {
    if (candidate.empty() ||
        candidate == disconnected ||
        candidate == kFxNodeName)
      continue;

    const auto* sink = findSinkByNodeName(candidate);

    if (!sink || sink->isVirtual)
      continue;

    g.realNodeName = candidate;

    flushBuffersInternal();

    if (makePlaybackStream()) {
      if (g_verbose)
        printf("[pw] output fallback: '%s' -> '%s'\n",
               disconnected.c_str(), candidate.c_str());

      return true;
    }
  }

  // Retain the disconnected target so it can reconnect later.
  g.realNodeName = disconnected;

  if (g_verbose)
    printf("[pw] no suitable previous output available\n");

  return false;
}

// ---- core / registry / metadata events ----

void onCoreDone(void*, uint32_t, int seq) {
  g.coreConnected.store(true, std::memory_order_relaxed);
  finishRouteDiscovery(seq);
  finishPhysicalWrite(seq);
}

void onCoreError(void*, uint32_t id, int seq, int res, const char* message) {
  if (g_verbose) {
    fprintf(stderr, "[pw] core error id=%u seq=%d res=%d: %s\n", id, seq, res, message ? message : "?");
  }
  if (id == PW_ID_CORE && (res == -EPIPE || res == -ECONNRESET)) {
    g.coreConnected.store(false, std::memory_order_relaxed);
    g.streamError.store(true, std::memory_order_relaxed);
  }
}

const pw_core_events kCoreEvents = []() {
  pw_core_events e{};
  e.version = PW_VERSION_CORE_EVENTS;
  e.done = onCoreDone;
  e.error = onCoreError;
  return e;
}();

void registryGlobal(void*, uint32_t id, uint32_t, const char* type, uint32_t, const struct spa_dict* props) {
  if (g.shuttingDown.load()) return;
  if (strcmp(type, PW_TYPE_INTERFACE_Node) == 0) {
    const char* mediaClass = props ? spa_dict_lookup(props, PW_KEY_MEDIA_CLASS) : nullptr;
    const char* nodeName = props ? spa_dict_lookup(props, PW_KEY_NODE_NAME) : nullptr;
    if (mediaClass && strcmp(mediaClass, "Audio/Sink") == 0 && nodeName) {
      const char* desc = spa_dict_lookup(props, PW_KEY_NODE_DESCRIPTION);
      const char* devId = spa_dict_lookup(props, PW_KEY_DEVICE_ID);
      const char* nodeVirt = spa_dict_lookup(props, PW_KEY_NODE_VIRTUAL);

      SinkInfo s;
      s.nodeName = nodeName;
      s.description = desc ? desc : nodeName;
      s.nodeId = id;
      if (devId) s.deviceId = (uint32_t)std::strtoul(devId, nullptr, 10);
      if (const char* profile = spa_dict_lookup(props, "card.profile.device"))
        s.profileDevice = (int32_t)std::strtol(profile, nullptr, 10);
      s.isVirtual = (devId == nullptr) || (nodeVirt && (strcmp(nodeVirt, "true") == 0 || strcmp(nodeVirt, "1") == 0));
      bool isFx = (s.nodeName == kFxNodeName);
      g.sinks[id] = s;
      if (isFx) g.fxsoundNodeId = id;
      if (g_verbose)
        printf("[pw] sink added id=%u name=%s (%s)%s%s\n", id, s.nodeName.c_str(), s.description.c_str(), isFx ? " [fxsound]" : "", s.isVirtual ? " [virtual]" : "");
      if (!isFx && g.realNodeName == s.nodeName && g.playStream == nullptr && g.coreConnected.load()) {
        makePlaybackStream();
      }
      if (!isFx && g_cb) {
        g_cb();
      }
    }
  } else if (strcmp(type, PW_TYPE_INTERFACE_Metadata) == 0) {
    const char* name = props ? spa_dict_lookup(props, "metadata.name") : nullptr;
    if (name && strcmp(name, "default") == 0 && g.meta == nullptr) {
      g.metaProxy = (pw_proxy*)pw_registry_bind(g.reg, id, PW_TYPE_INTERFACE_Metadata, PW_VERSION_METADATA, 0);
      g.meta = (pw_metadata*)g.metaProxy;
      if (g.meta) {
        static const pw_metadata_events ev = []() {
          pw_metadata_events e{};
          e.version = PW_VERSION_METADATA_EVENTS;
          e.property = [](void*, uint32_t subject, const char* key, const char*, const char* value) -> int {
            if (key && subject == 0 && g.loop) {
              bool effective = strcmp(key, "default.audio.sink") == 0;
              bool configured = strcmp(key, "default.configured.audio.sink") == 0;
              if (effective || configured) {
                std::string name2 = jsonNameValue(value);
                if (effective && g.defaultSinkName != name2) {
                  g.defaultSinkName = name2;
                  updateVolumeRouting();
                }
                if (g_verbose) printf("[pw] metadata %s -> '%s'\n", key, name2.c_str());
              }
            }
            return 0;
          };
          return e;
        }();
        pw_metadata_add_listener(g.meta, &g.metaListener, &ev, nullptr);
      }
    }
  }
}

void registryGlobalRemove(void*, uint32_t id) {
  if (g.shuttingDown.load()) return;
  if (id == g.realDeviceId && id != SPA_ID_INVALID) {
    clearRealVolume();
  }
  auto it = g.sinks.find(id);
  if (it == g.sinks.end()) return;
  bool isFx = (it->second.nodeName == kFxNodeName);
  bool isReal = (it->second.nodeName == g.realNodeName);
  if (isFx) g.fxsoundNodeId = 0;
  if (g_verbose) printf("[pw] sink removed id=%u name=%s\n", id, it->second.nodeName.c_str());
  g.sinks.erase(it);

  if (isReal) {
    if (g.playStream) {
      pw_stream_destroy(g.playStream);
      g.playStream = nullptr;
    }
    clearRealVolume();
    flushBuffersInternal();

    if (g.startupComplete && !g.shuttingDown.load())
      recoverDisconnectedOutput();
  }

  if (!isFx && g_cb) {
    g_cb();
  }
}

// ---- Physical master volume (control loop only) ----

bool readVolume(const spa_pod* param, SinkVolume& state) {
  bool found = false;
  const spa_pod_prop* p;
  const auto* obj = (const spa_pod_object*)param;
  SPA_POD_OBJECT_FOREACH(obj, p) {
    if (p->key == SPA_PROP_mute) {
      bool value = false;
      if (spa_pod_get_bool(&p->value, &value) == 0) {
        state.muted = value;
        state.muteKnown = true;
        found = true;
      }
    } else if (p->key == SPA_PROP_channelVolumes) {
      uint32_t count = 0;
      const auto* values = (const float*)spa_pod_get_array(&p->value, &count);
      if (values && count > 0 && count <= SPA_AUDIO_MAX_CHANNELS &&
          std::all_of(values, values + count, [](float v) {
            return std::isfinite(v) && v >= 0.0f;
          })) {
        state.channels.assign(values, values + count);
        found = true;
      }
    }
  }
  return found;
}

bool writeVolume(pw_node* node, const SinkVolume& value) {
  if (!node || !value.known()) return false;
  uint8_t buf[1024];
  spa_pod_builder b;
  spa_pod_frame f;
  spa_pod_builder_init(&b, buf, sizeof(buf));
  spa_pod_builder_push_object(&b, &f, SPA_TYPE_OBJECT_Props, SPA_PARAM_Props);
  spa_pod_builder_prop(&b, SPA_PROP_mute, 0);
  spa_pod_builder_bool(&b, value.muted);
  spa_pod_builder_prop(&b, SPA_PROP_channelVolumes, 0);
  spa_pod_builder_array(&b, sizeof(float), SPA_TYPE_Float,
                        (uint32_t)value.channels.size(), value.channels.data());
  const auto* pod = (const spa_pod*)spa_pod_builder_pop(&b, &f);
  return pod && pw_node_set_param(node, SPA_PARAM_Props, 0, pod) >= 0;
}

// Hardware-backed sinks with an active route must be controlled through
// SPA_PARAM_Route, not the node's independent software channel volumes.
bool writePhysicalVolume(const SinkVolume& value) {
  if (!g.routeDiscoveryComplete || !value.known()) return false;
  if (g.routeIndex < 0)
    return writeVolume(g.realNode, value);
  if (!g.realDevice || g.profileDevice < 0) return false;

  uint8_t buf[2048];
  spa_pod_builder b;
  spa_pod_frame route, props;
  spa_pod_builder_init(&b, buf, sizeof(buf));
  spa_pod_builder_push_object(&b, &route, SPA_TYPE_OBJECT_ParamRoute, SPA_PARAM_Route);
  spa_pod_builder_prop(&b, SPA_PARAM_ROUTE_index, 0);
  spa_pod_builder_int(&b, g.routeIndex);
  spa_pod_builder_prop(&b, SPA_PARAM_ROUTE_device, 0);
  spa_pod_builder_int(&b, g.profileDevice);
  spa_pod_builder_prop(&b, SPA_PARAM_ROUTE_props, 0);
  spa_pod_builder_push_object(&b, &props, SPA_TYPE_OBJECT_Props, SPA_PARAM_Props);
  spa_pod_builder_prop(&b, SPA_PROP_channelVolumes, 0);
  spa_pod_builder_array(&b, sizeof(float), SPA_TYPE_Float,
                        (uint32_t)value.channels.size(), value.channels.data());
  spa_pod_builder_prop(&b, SPA_PROP_mute, 0);
  spa_pod_builder_bool(&b, value.muted);
  spa_pod_builder_pop(&b, &props);
  spa_pod_builder_prop(&b, SPA_PARAM_ROUTE_save, 0);
  spa_pod_builder_bool(&b, true);
  const auto* pod = (const spa_pod*)spa_pod_builder_pop(&b, &route);

  if (g_verbose)
    printf("[pw] physical route volume: device=%u route=%d profile-device=%d gain=%.6f mute=%d\n",
           g.realDeviceId, g.routeIndex, g.profileDevice, peakVolume(value), (int)value.muted);
  return pod && pw_device_set_param(g.realDevice, SPA_PARAM_Route, 0, pod) >= 0;
}

void updateVolumeGate() {
  const bool ready = g.routeDiscoveryComplete && g.volumeMirrorEnabled && g.fxVolume.known() &&
      g.realVolume.known() && !g.pendingFx && !g.pendingReal &&
      !g.realVolume.muted && !g.fxVolume.muted;
  g_volumeMute.store(!ready, std::memory_order_release);
}

void adoptPhysicalVolume() {
  // The physical sink is authoritative at startup, reactivation, and device
  // changes. Never push a stale virtual volume to newly connected hardware.
  if (!g.routeDiscoveryComplete || !g.volumeMirrorEnabled || !g.fxVolume.known() ||
      !g.realVolume.known() || g.pendingReal || g.pendingFx) {
    updateVolumeGate();
    return;
  }
  auto desired = projectVolume(g.realVolume, g.fxVolume);
  if (!sameVolume(desired, g.fxVolume)) {
    g_volumeMute.store(true);
    if (writeVolume(g.fxNode, desired))
      g.pendingFx = std::move(desired);
    else {
      fprintf(stderr, "[pw] virtual volume synchronisation rejected; output muted\n");
      return;
    }
  }
  updateVolumeGate();
}

void sendVirtualVolume() {
  if (!g.routeDiscoveryComplete || !g.volumeMirrorEnabled || !g.realVolume.known() ||
      !g.fxVolume.known() || g.pendingFx || g.pendingReal) return;
  auto desired = projectVolume(g.fxVolume, g.realVolume);
  // Normal UI range ends at 150%; retain the existing physical level when
  // merely adopting it, but bound a new virtual request.
  for (auto& v : desired.channels) v = std::min(v, 3.375f);
  if (sameVolume(desired, g.realVolume)) {
    adoptPhysicalVolume();
    return;
  }
  g_volumeMute.store(true);
  if (writePhysicalVolume(desired)) {
    g.pendingReal = std::move(desired);
    g.sentFxRequest = g.fxVolume;
    if (g.routeIndex >= 0)
      pw_device_enum_params(g.realDevice, 0, SPA_PARAM_Route, 0, UINT32_MAX, nullptr);
    else
      pw_node_enum_params(g.realNode, 0, SPA_PARAM_Props, 0, UINT32_MAX, nullptr);
    g.volumeWriteSeq = pw_core_sync(g.core, PW_ID_CORE, 0);
  } else {
    fprintf(stderr, "[pw] physical volume request rejected; output muted\n");
  }
}

void updateVolumeRouting() {
  g.volumeWriteSeq = -1;
  g.volumeMirrorEnabled = g.defaultSinkName == kFxNodeName;
  g_volumeMute.store(true);
  g.pendingFx.reset();
  g.pendingReal.reset();
  g.sentFxRequest.reset();
  adoptPhysicalVolume();
}

void onFxNodeParam(void*, int, uint32_t id, uint32_t, uint32_t,
                   const spa_pod* param) {
  if (id != SPA_PARAM_Props || !param || g.shuttingDown.load()) return;
  const auto previous = g.fxVolume;
  if (!readVolume(param, g.fxVolume) || !g.fxVolume.known()) return;
  g_volumeLeft.store(g.fxVolume.channels[0]);
  g_volumeRight.store(g.fxVolume.channels[g.fxVolume.channels.size() > 1 ? 1 : 0]);
  if (!g.volumeMirrorEnabled || !g.realVolume.known()) return;
  if (g.pendingFx) {
    // Acknowledge our write, never treat its echo as a new hardware request.
    if (sameVolume(g.fxVolume, *g.pendingFx)) {
      g.pendingFx.reset();
      adoptPhysicalVolume();
    }
    return;
  }
  if (!previous.known()) {
    adoptPhysicalVolume();
    return;
  }
  if (!sameVolume(previous, g.fxVolume)) {
    if (g.pendingReal) {
      // Latest observed virtual state is sent after the outstanding request.
      g_volumeMute.store(true);
    } else {
      sendVirtualVolume();
    }
  }
}

void acceptPhysicalVolume(const SinkVolume& value) {
  const auto previous = g.realVolume;
  g.realVolume = value;
  if (!g.routeDiscoveryComplete || !g.realVolume.known() || !g.volumeMirrorEnabled) return;
  if (g.pendingReal) {
    // Some hardware quantises volume. Accept a changed hardware value as
    // authoritative, but do not acknowledge unrelated duplicate events.
    if (!sameVolume(g.realVolume, *g.pendingReal) &&
        sameVolume(previous, g.realVolume)) return;
    const bool queued = g.sentFxRequest &&
        !sameVolume(*g.sentFxRequest, g.fxVolume);
    g.pendingReal.reset();
    g.sentFxRequest.reset();
    if (queued) {
      sendVirtualVolume();
      return;
    }
  }
  adoptPhysicalVolume();
}

void finishPhysicalWrite(int seq) {
  if (g.volumeWriteSeq < 0 || seq != g.volumeWriteSeq) return;
  g.volumeWriteSeq = -1;
  if (!g.pendingReal) return;

  // An ALSA hardware step may round back to the existing gain. For a tiny
  // rounding difference, restore the actual reported value; never reopen
  // the mute gate on a substantially unacknowledged volume change.
  bool near = g.realVolume.known() &&
      g.realVolume.muted == g.pendingReal->muted &&
      g.realVolume.channels.size() == g.pendingReal->channels.size();
  if (near) {
    for (size_t i = 0; i < g.realVolume.channels.size(); ++i)
      if (std::abs(std::cbrt(g.realVolume.channels[i]) -
                   std::cbrt(g.pendingReal->channels[i])) > 0.01f)
        near = false;
  }
  if (near) {
    const bool queued = g.sentFxRequest &&
        !sameVolume(*g.sentFxRequest, g.fxVolume);
    g.pendingReal.reset();
    g.sentFxRequest.reset();
    if (queued) sendVirtualVolume();
    else adoptPhysicalVolume();
  } else if (g_verbose) {
    printf("[pw] physical volume awaiting matching report; output gated\n");
  }
}

void onRealNodeParam(void*, int, uint32_t id, uint32_t, uint32_t,
                     const spa_pod* param) {
  if (id != SPA_PARAM_Props || !param || g.shuttingDown.load()) return;
  if (!readVolume(param, g.nodeVolume) || !g.nodeVolume.known()) return;
  // Node Props are a fallback only for devices without a matching route.
  if (g.routeDiscoveryComplete && g.routeIndex < 0)
    acceptPhysicalVolume(g.nodeVolume);
}

void onRealDeviceParam(void*, int, uint32_t id, uint32_t, uint32_t,
                       const spa_pod* param) {
  if (id != SPA_PARAM_Route || !param || g.shuttingDown.load()) return;
  int32_t index = -1, device = -1;
  const spa_pod* routeProps = nullptr;
  const spa_pod_prop* p;
  const auto* obj = (const spa_pod_object*)param;
  SPA_POD_OBJECT_FOREACH(obj, p) {
    if (p->key == SPA_PARAM_ROUTE_index)
      spa_pod_get_int(&p->value, &index);
    else if (p->key == SPA_PARAM_ROUTE_device)
      spa_pod_get_int(&p->value, &device);
    else if (p->key == SPA_PARAM_ROUTE_props)
      routeProps = &p->value;
  }
  if (index < 0 || device != g.profileDevice || !routeProps) return;
  SinkVolume value;
  if (!readVolume(routeProps, value) || !value.known()) return;

  if (g.routeIndex != index) {
    // A port change (e.g. speakers -> headphones) has its own saved volume.
    // Forget previous requests and adopt the new route before unmuting.
    g_volumeMute.store(true);
    g.pendingFx.reset();
    g.pendingReal.reset();
    g.sentFxRequest.reset();
    g.volumeWriteSeq = -1;
    g.routeIndex = index;
    g.realVolume = {};
    if (g_verbose)
      printf("[pw] using physical device route %d (profile-device=%d)\n",
             index, device);
  }
  acceptPhysicalVolume(value);
}

void finishRouteDiscovery(int seq) {
  if (g.routeDiscoverySeq < 0 || seq != g.routeDiscoverySeq) return;
  g.routeDiscoverySeq = -1;
  g.routeDiscoveryComplete = true;
  if (g.routeIndex < 0) {
    if (g_verbose) printf("[pw] no matching device route; using node volume\n");
    acceptPhysicalVolume(g.nodeVolume);
  } else {
    adoptPhysicalVolume();
  }
}

void onRealDeviceInfo(void*, const pw_device_info*) {
  if (!g.realDevice || g.routeSubscribed) return;
  g.routeSubscribed = true;
  uint32_t id = SPA_PARAM_Route;
  pw_device_subscribe_params(g.realDevice, &id, 1);
  pw_device_enum_params(g.realDevice, 0, SPA_PARAM_Route, 0, UINT32_MAX, nullptr);
  // Wait for the initial subscribed/enumerated route events before deciding
  // whether node Props are needed as a fallback.
  g.routeDiscoverySeq = pw_core_sync(g.core, PW_ID_CORE, 0);
}

const pw_device_events kRealDeviceEvents = []() {
  pw_device_events e{};
  e.version = PW_VERSION_DEVICE_EVENTS;
  e.info = onRealDeviceInfo;
  e.param = onRealDeviceParam;
  return e;
}();

void onFxNodeInfo(void*, const pw_node_info*) {
  if (!g.fxNode) return;
  uint32_t id = SPA_PARAM_Props;
  pw_node_subscribe_params(g.fxNode, &id, 1);
}

void onRealNodeInfo(void*, const pw_node_info* info) {
  if (!g.realNode) return;
  if (!g.realNodeInfoSeen) {
    g.realNodeInfoSeen = true;
    if (info && info->props) {
      if (const char* device = spa_dict_lookup(info->props, PW_KEY_DEVICE_ID))
        g.realDeviceId = (uint32_t)std::strtoul(device, nullptr, 10);
      if (const char* profile = spa_dict_lookup(info->props, "card.profile.device"))
        g.profileDevice = (int32_t)std::strtol(profile, nullptr, 10);
    }
    if (g.realDeviceId != SPA_ID_INVALID && g.profileDevice >= 0) {
      g.realDevice = (pw_device*)pw_registry_bind(g.reg, g.realDeviceId,
          PW_TYPE_INTERFACE_Device, PW_VERSION_DEVICE, 0);
      if (g.realDevice) {
        g.realDeviceListener = {};
        pw_device_add_listener(g.realDevice, &g.realDeviceListener,
                               &kRealDeviceEvents, nullptr);
      } else {
        // A card that cannot be bound must not receive guessed node writes.
        fprintf(stderr, "[pw] unable to bind physical audio device; output muted\n");
      }
    } else {
      g.routeDiscoveryComplete = true;
      if (g_verbose) printf("[pw] output has no card/profile device; using node volume\n");
    }
  }
  uint32_t id = SPA_PARAM_Props;
  pw_node_subscribe_params(g.realNode, &id, 1);
}

const pw_node_events kFxNodeEvents = []() {
  pw_node_events e{};
  e.version = PW_VERSION_NODE_EVENTS;
  e.info = onFxNodeInfo;
  e.param = onFxNodeParam;
  return e;
}();

const pw_node_events kRealNodeEvents = []() {
  pw_node_events e{};
  e.version = PW_VERSION_NODE_EVENTS;
  e.info = onRealNodeInfo;
  e.param = onRealNodeParam;
  return e;
}();

void clearRealVolume() {
  g_volumeMute.store(true);
  g.realVolume = {};
  g.nodeVolume = {};
  g.pendingReal.reset();
  g.pendingFx.reset();
  g.sentFxRequest.reset();
  g.routeIndex = g.profileDevice = -1;
  g.realDeviceId = SPA_ID_INVALID;
  g.routeDiscoverySeq = -1;
  g.volumeWriteSeq = -1;
  g.routeDiscoveryComplete = true;
  g.routeSubscribed = false;
  g.realNodeInfoSeen = false;
  if (g.realDevice) {
    spa_hook_remove(&g.realDeviceListener);
    pw_proxy_destroy((pw_proxy*)g.realDevice);
    g.realDevice = nullptr;
  }
  if (g.realNode) {
    spa_hook_remove(&g.realNodeListener);
    pw_proxy_destroy((pw_proxy*)g.realNode);
    g.realNode = nullptr;
  }
}

void bindRealVolume() {
  clearRealVolume();
  auto* sink = findSinkByNodeName(g.realNodeName);
  if (!sink) return;
  g.realDeviceId = sink->deviceId;
  g.profileDevice = sink->profileDevice;
  // Wait for the full node info: registry-global properties need not contain
  // card.profile.device, but the initial node info normally does.
  g.routeDiscoveryComplete = false;
  g.realNode = (pw_node*)pw_registry_bind(g.reg, sink->nodeId,
      PW_TYPE_INTERFACE_Node, PW_VERSION_NODE, 0);
  if (g.realNode) {
    g.realNodeListener = {};
    pw_node_add_listener(g.realNode, &g.realNodeListener, &kRealNodeEvents, nullptr);
  }
}

// ---- streams ----

void capProcess(void*) {
  pw_buffer* b = pw_stream_dequeue_buffer(g.capStream);
  if (!b || !b->buffer) return;
  spa_data* d = &b->buffer->datas[0];
  if (d->data && d->chunk && d->chunk->size > 0) {
    const float* src = (const float*)((const uint8_t*)d->data + d->chunk->offset);
    size_t frames = d->chunk->size / (kCh * sizeof(float));
    size_t pushed = ring_push(g_capRing, g_capW, g_capR, src, frames);
    if (pushed < frames) g_drift.overruns.fetch_add(1, std::memory_order_relaxed);  // worker behind; newest dropped
  }
  pw_stream_queue_buffer(g.capStream, b);
}

void playProcess(void*) {
  pw_buffer* b = pw_stream_dequeue_buffer(g.playStream);
  if (!b || !b->buffer) return;
  spa_data* d = &b->buffer->datas[0];
  if (d->data) {
    size_t maxFrames = d->maxsize / (kCh * sizeof(float));
    size_t frames = std::min(maxFrames, (size_t)(b->requested ? b->requested : maxFrames));
    consumeFlushRequest(
        g_playFlushRequested, g_playW, g_playR);
    size_t got = ring_pop(g_playRing, g_playW, g_playR, (float*)d->data, frames);
    if (got < frames) {
      memset((float*)d->data + got * kCh, 0, (frames - got) * kCh * sizeof(float));
      g_drift.underruns.fetch_add(1, std::memory_order_relaxed);
    }
    // The physical sink owns listening gain. Ramp only the mute/sync gate.
    const bool muted =
        g_volumeMute.load(std::memory_order_relaxed)
        || g_muted.load(std::memory_order_relaxed);

    const float targetLeft = muted ? 0.0f : 1.0f;
    const float targetRight = muted ? 0.0f : 1.0f;

    // Maximum gain change per frame.
    // Full-scale transition takes about 10ms at 48kHz.
    constexpr float ramp = 1.0f / 480.0f;

    float* output = static_cast<float*>(d->data);

    for (size_t i = 0; i < frames; ++i) {
      g_currentGainLeft += std::clamp(
          targetLeft - g_currentGainLeft,
          -ramp, ramp);

      g_currentGainRight += std::clamp(
          targetRight - g_currentGainRight,
          -ramp, ramp);

      output[i * kCh] *= g_currentGainLeft;
      output[i * kCh + 1] *= g_currentGainRight;
    }

    d->chunk->offset = 0;
    d->chunk->stride = (uint32_t)(kCh * sizeof(float));
    d->chunk->size = (uint32_t)(frames * kCh * sizeof(float));
  }
  pw_stream_queue_buffer(g.playStream, b);
}

void playStateChanged(void*, enum pw_stream_state old, enum pw_stream_state state, const char* error) {
  if (g_verbose) {
    printf("[pw] playStream state %s -> %s%s%s\n",
           pw_stream_state_as_string(old), pw_stream_state_as_string(state),
           error ? ": " : "", error ? error : "");
  }
  if (state == PW_STREAM_STATE_STREAMING || state == PW_STREAM_STATE_PAUSED) {
    g.streamError.store(false, std::memory_order_relaxed);
  } else if (state == PW_STREAM_STATE_ERROR) {
    g.streamError.store(true, std::memory_order_relaxed);
  }
}

const pw_stream_events kCapEvents = []() {
  pw_stream_events e{};
  e.version = PW_VERSION_STREAM_EVENTS;
  e.process = capProcess;
  return e;
}();

const pw_stream_events kPlayEvents = []() {
  pw_stream_events e{};
  e.version = PW_VERSION_STREAM_EVENTS;
  e.process = playProcess;
  e.state_changed = playStateChanged;
  return e;
}();

spa_audio_info_raw fxCapsRaw() {
  spa_audio_info_raw raw{};
  raw.format = SPA_AUDIO_FORMAT_F32;
  raw.rate = 48000;
  raw.channels = 2;
  raw.position[0] = SPA_AUDIO_CHANNEL_FL;
  raw.position[1] = SPA_AUDIO_CHANNEL_FR;
  return raw;
}

bool connectStream(pw_stream* s, pw_direction dir) {
  uint8_t paramBuf[1024];
  spa_pod_builder b;
  spa_pod_builder_init(&b, paramBuf, sizeof(paramBuf));
  spa_audio_info_raw raw = fxCapsRaw();
  const spa_pod* params[1] = {spa_format_audio_raw_build(&b, SPA_PARAM_EnumFormat, &raw)};
  return pw_stream_connect(s, dir, PW_ID_ANY,
                           (pw_stream_flags)(PW_STREAM_FLAG_AUTOCONNECT | PW_STREAM_FLAG_MAP_BUFFERS | PW_STREAM_FLAG_RT_PROCESS),
                           params, 1) >= 0;
}

bool makeStreams() {
  if (g.realNodeName.empty() || g.realNodeName == kFxNodeName) return false;
  if (!findSinkByNodeName(g.realNodeName)) return false;
  bindRealVolume();

  pw_properties* cp = pw_properties_new(
      PW_KEY_MEDIA_TYPE, "Audio",
      PW_KEY_MEDIA_CATEGORY, "Capture",
      PW_KEY_MEDIA_ROLE, "Music",
      PW_KEY_STREAM_CAPTURE_SINK, "true",
      PW_KEY_TARGET_OBJECT, kFxNodeName,
      PW_KEY_NODE_NAME, "cfx_audio_capture",
      PW_KEY_NODE_LATENCY, "1024/48000",
      PW_KEY_NODE_DONT_RECONNECT, "true",
      "node.dont-fallback", "true",
      nullptr);
  g.capStream = pw_stream_new(
      g.core, "cfx-audio-capture", cp);

  if (g.capStream) {
    g.capListener = {};
    pw_stream_add_listener(
        g.capStream, &g.capListener, &kCapEvents, nullptr);
  }

  pw_properties* pp = pw_properties_new(
      PW_KEY_MEDIA_TYPE, "Audio",
      PW_KEY_MEDIA_CATEGORY, "Playback",
      PW_KEY_MEDIA_ROLE, "Music",
      PW_KEY_TARGET_OBJECT, g.realNodeName.c_str(),
      PW_KEY_NODE_NAME, "cfx_audio_playback",
      PW_KEY_NODE_LATENCY, "1024/48000",
      PW_KEY_NODE_DONT_RECONNECT, "true",
      "node.dont-fallback", "true",
      nullptr);
  g.playStream = pw_stream_new(
      g.core, "cfx-audio-playback", pp);

  if (g.playStream) {
    g.playListener = {};
    pw_stream_add_listener(
        g.playStream, &g.playListener, &kPlayEvents, nullptr);
  }

  if (!g.capStream || !g.playStream) {
    destroyStreams();
    return false;
  }

  if (!connectStream(g.capStream, PW_DIRECTION_INPUT)) {
    destroyStreams();
    return false;
  }
  if (!connectStream(g.playStream, PW_DIRECTION_OUTPUT)) {
    destroyStreams();
    return false;
  }
  return true;
}

void destroyStreams() {
  if (g.capStream) { pw_stream_destroy(g.capStream); g.capStream = nullptr; }
  if (g.playStream) { pw_stream_destroy(g.playStream); g.playStream = nullptr; }
}

bool makePlaybackStream() {
  // Output-switch path: recreate only the playback stream.
  if (g.playStream) { pw_stream_destroy(g.playStream); g.playStream = nullptr; }
  clearRealVolume();
  if (g.realNodeName.empty() || g.realNodeName == kFxNodeName) return false;
  if (!findSinkByNodeName(g.realNodeName)) return false;
  bindRealVolume();

  pw_properties* pp = pw_properties_new(
      PW_KEY_MEDIA_TYPE, "Audio",
      PW_KEY_MEDIA_CATEGORY, "Playback",
      PW_KEY_MEDIA_ROLE, "Music",
      PW_KEY_TARGET_OBJECT, g.realNodeName.c_str(),
      PW_KEY_NODE_NAME, "cfx_audio_playback",
      PW_KEY_NODE_LATENCY, "1024/48000",
      PW_KEY_NODE_DONT_RECONNECT, "true",
      "node.dont-fallback", "true",
      nullptr);
  g.playStream = pw_stream_new(
      g.core, "cfx-audio-playback", pp);

  if (g.playStream) {
    g.playListener = {};
    pw_stream_add_listener(
        g.playStream, &g.playListener, &kPlayEvents, nullptr);
  }
  if (!g.playStream) return false;
  if (!connectStream(g.playStream, PW_DIRECTION_OUTPUT)) {
    pw_stream_destroy(g.playStream);
    g.playStream = nullptr;
    return false;
  }
  return true;
}

bool makeSink() {
  pw_properties* sp = pw_properties_new(
      PW_KEY_FACTORY_NAME, "support.null-audio-sink",  // required by core create_object on 1.x
      PW_KEY_MEDIA_CLASS, "Audio/Sink",
      PW_KEY_NODE_NAME, kFxNodeName,
      PW_KEY_NODE_DESCRIPTION, kFxDescription,
      "priority.session", "1",
      PW_KEY_OBJECT_LINGER, "false",
      PW_KEY_NODE_PAUSE_ON_IDLE, "false",
      "session.suspend-timeout-seconds", "0",
      SPA_KEY_AUDIO_POSITION, "FL,FR",
      "monitor.channel-volumes", "false",
      PW_KEY_NODE_LATENCY, "1024/48000",
      nullptr);
  g.sinkProxy = (pw_proxy*)pw_core_create_object(g.core, "adapter", PW_TYPE_INTERFACE_Node, PW_VERSION_NODE, &sp->dict, 0);
  pw_properties_free(sp);
  return g.sinkProxy != nullptr;
}

std::string currentDefaultFromWpctl() {
  if (!g.defaultSinkName.empty()) return g.defaultSinkName;
  int pfd[2];
  if (pipe(pfd) != 0) return "";
  pid_t pid = fork();
  if (pid == 0) {
    close(pfd[0]);
    dup2(pfd[1], STDOUT_FILENO);
    int devnull = open("/dev/null", O_WRONLY);
    if (devnull >= 0) { dup2(devnull, STDERR_FILENO); close(devnull); }
    close(pfd[1]);
    execlp("pw-metadata", "pw-metadata", "-n", "default", "0", "default.audio.sink", nullptr);
    _exit(127);
  }
  close(pfd[1]);
  if (pid < 0) { close(pfd[0]); return ""; }
  char buf[1024] = {0};
  ssize_t n = read(pfd[0], buf, sizeof(buf) - 1);
  close(pfd[0]);
  waitpid(pid, nullptr, 0);
  if (n <= 0) return "";
  char* v = strstr(buf, "value:'");
  if (!v) return "";
  v += 7;
  char* end = strchr(v, '\'');
  if (!end) return "";
  *end = 0;
  return jsonNameValue(v);
}

void setDefaultViaWpctl(const std::string& nodeName) {
  uint32_t id = 0;
  if (nodeName == kFxNodeName) {
    id = g.fxsoundNodeId;
  } else {
    SinkInfo* s = findSinkByNodeName(nodeName);
    if (s) id = s->nodeId;
  }
  if (!id) return;
  std::string idStr = std::to_string(id);
  pid_t pid = fork();
  if (pid == 0) {
    int devnull = open("/dev/null", O_WRONLY);
    if (devnull >= 0) { dup2(devnull, STDOUT_FILENO); dup2(devnull, STDERR_FILENO); close(devnull); }
    execlp("wpctl", "wpctl", "set-default", idStr.c_str(), nullptr);
    _exit(127);
  } else if (pid > 0) {
    waitpid(pid, nullptr, 0);
  }
}

bool setDefaultMeta(const std::string& nodeName) {
  if (!g.meta) return false;
  std::string json = std::string("{\"name\": \"") + nodeName + "\"}";
  return pw_metadata_set_property(
      g.meta, 0, "default.configured.audio.sink",
      "Spa:String:JSON", json.c_str()) >= 0;
}

}  // namespace

// ================= exported API =================

void pwSetVerbose(bool v) { g_verbose = v; }
bool pwVerbose() { return g_verbose; }

void pwSetDeviceCallback(PwDeviceCb cb) { g_cb = std::move(cb); }
PwDrift pwDrift() {
  return {
    g_drift.underruns.load(std::memory_order_relaxed),
    g_drift.overruns.load(std::memory_order_relaxed),
    g_drift.corrections.load(std::memory_order_relaxed)
  };
}
float pwFxsoundVolume() {
  if (g_volumeMute.load())
    return 0.0f;

  return std::max(
      g_volumeLeft.load(),
      g_volumeRight.load());
}

// RAII ownership of the PipeWire thread-loop lock.
class PwLoopLock final {
public:
  explicit PwLoopLock(pw_thread_loop* loop)
      : loop_(loop) {
    lock();
  }

  ~PwLoopLock() {
    unlock();
  }

  PwLoopLock(const PwLoopLock&) = delete;
  PwLoopLock& operator=(const PwLoopLock&) = delete;

  void lock() {
    if (!locked_) {
      pw_thread_loop_lock(loop_);
      locked_ = true;
    }
  }

  void unlock() {
    if (locked_) {
      pw_thread_loop_unlock(loop_);
      locked_ = false;
    }
  }

private:
  pw_thread_loop* loop_;
  bool locked_ = false;
};

static bool initialisePipeWire(
    const std::string& prevSink, int /*bufferMs*/) {
  if (g.startupComplete) return true;
  if (g.loop || g.libraryInitialised) return false;

  if (const char* v = std::getenv("FXSOUND_PW_VERBOSE")) g_verbose = (*v != '0');
  resetAudioRuntimeState();

  pw_init(nullptr, nullptr);
  g.libraryInitialised = true;
  g_capRing.assign(kMaxQ * kCh, 0.0f);
  g_playRing.assign(kMaxQ * kCh, 0.0f);

  g.loop = pw_thread_loop_new("cfx-audio-pw", nullptr);
  if (!g.loop) return false;
  if (pw_thread_loop_start(g.loop) != 0) return false;
  g.loopStarted = true;

  PwLoopLock loopLock(g.loop);
  g.ctx = pw_context_new(pw_thread_loop_get_loop(g.loop), nullptr, 0);
  if (!g.ctx) { loopLock.unlock(); return false; }
  g.core = pw_context_connect(g.ctx, nullptr, 0);
  if (!g.core) { loopLock.unlock(); return false; }

  static pw_core_events coreEv = kCoreEvents;
  pw_core_add_listener(g.core, &g.coreListener, &coreEv, nullptr);

  g.reg = pw_core_get_registry(g.core, PW_VERSION_REGISTRY, 0);
  if (!g.reg) {
    loopLock.unlock();
    return false;
  }
  g.regProxy = (pw_proxy*)g.reg;
  static pw_registry_events regEv = []() {
    pw_registry_events e{};
    e.version = PW_VERSION_REGISTRY_EVENTS;
    e.global = registryGlobal;
    e.global_remove = registryGlobalRemove;
    return e;
  }();
  pw_registry_add_listener(g.reg, &g.regListener, &regEv, nullptr);

  // previous default: caller-provided, else state file
  std::string prev = prevSink.empty() ? readPrevSinkFile() : prevSink;
  if (prev == kFxNodeName) prev.clear();
  g.prevSink = prev;

  // create the fxsound virtual sink
  if (!makeSink()) { loopLock.unlock(); return false; }

  // wait for the registry to report it (up to 10s); metadata events settle too
  for (int i = 0; i < 100 && (!g.fxsoundNodeId || g.defaultSinkName.empty()); i++) {
    loopLock.unlock();
    std::this_thread::sleep_for(std::chrono::milliseconds(100));
    loopLock.lock();
    pw_core_sync(g.core, 0, 1);
  }
  if (!g.fxsoundNodeId) { loopLock.unlock(); return false; }

  // record previous default: if the saved one is missing, stale, or virtual, adopt active default (if non-virtual)
  // Prefer the current effective output over stale saved state.
  SinkInfo* activeSink = findSinkByNodeName(g.defaultSinkName);
  if (activeSink && activeSink->nodeName != kFxNodeName)
    g.prevSink = activeSink->nodeName;

  SinkInfo* prevSinkInfo = findSinkByNodeName(g.prevSink);
  if (!prevSinkInfo || prevSinkInfo->isVirtual || g.prevSink == kFxNodeName) {
    std::string def = g.defaultSinkName.empty() ? currentDefaultFromWpctl() : g.defaultSinkName;
    SinkInfo* defSink = findSinkByNodeName(def);
    if (defSink && !defSink->isVirtual && def != kFxNodeName) {
      g.prevSink = def;
    } else {
      g.prevSink.clear();
      for (auto& entry : g.sinks) {
        if (entry.second.nodeName != kFxNodeName && !entry.second.isVirtual) {
          g.prevSink = entry.second.nodeName;
          break;
        }
      }
    }
  }
  if (!g.prevSink.empty()) writePrevSinkFile(g.prevSink);
  g.realNodeName = g.prevSink;
  SinkInfo* realSinkInfo = findSinkByNodeName(g.realNodeName);
  if (!realSinkInfo || realSinkInfo->isVirtual || g.realNodeName == kFxNodeName) {
    g.realNodeName.clear();
    for (auto& entry : g.sinks) {
      if (entry.second.nodeName != kFxNodeName && !entry.second.isVirtual) {
        g.realNodeName = entry.second.nodeName;
        break;
      }
    }
    if (g.realNodeName.empty()) {
      for (auto& entry : g.sinks) {
        if (entry.second.nodeName != kFxNodeName) {
          g.realNodeName = entry.second.nodeName;
          break;
        }
      }
    }
  }

  // bind fxsound node for volume events
  g.fxNode = (pw_node*)pw_registry_bind(g.reg, g.fxsoundNodeId, PW_TYPE_INTERFACE_Node, PW_VERSION_NODE, 0);
  if (g.fxNode) {
    static pw_node_events fxNodeEv = kFxNodeEvents;
    pw_node_add_listener(g.fxNode, &g.fxNodeListener, &fxNodeEv, nullptr);
  }

  // Prepare streams without explicitly changing system audio routing.
  // Routing activation is controlled by the application.
  bool ok = makeStreams();
  g.startupComplete = ok;
  updateVolumeRouting();

  if (g_verbose)
    printf("[pw] startup %s (prev='%s' real='%s')\n", ok ? "OK" : "FAILED", g.prevSink.c_str(), g.realNodeName.c_str());
  return ok;
}

// Lifecycle operations must be serialised by the caller.
// The external DSP worker must already have stopped.
static void releasePipeWireResources() {
  g.shuttingDown.store(true);

  if (g.loop && g.loopStarted)
    pw_thread_loop_lock(g.loop);

  destroyStreams();

  if (g.fxNode) {
    spa_hook_remove(&g.fxNodeListener);
    pw_proxy_destroy((pw_proxy*)g.fxNode);
    g.fxNode = nullptr;
  }

  clearRealVolume();

  if (g.sinkProxy) {
    pw_proxy_destroy(g.sinkProxy);
    g.sinkProxy = nullptr;
  }

  if (g.metaProxy) {
    pw_proxy_destroy(g.metaProxy);
    g.metaProxy = nullptr;
    g.meta = nullptr;
  }

  if (g.regProxy) {
    pw_proxy_destroy(g.regProxy);
    g.regProxy = nullptr;
    g.reg = nullptr;
  }

  if (g.loop && g.loopStarted) {
    pw_thread_loop_unlock(g.loop);
    pw_thread_loop_stop(g.loop);
  }

  if (g.core)
    pw_core_disconnect(g.core);

  if (g.ctx)
    pw_context_destroy(g.ctx);

  if (g.loop)
    pw_thread_loop_destroy(g.loop);

  const bool deinitialise = g.libraryInitialised;

  g_cb = {};
  g.reset();

  resetAudioRuntimeState();

  g_capRing.clear();
  g_playRing.clear();

  if (deinitialise)
    pw_deinit();
}

void pwShutdown(const std::string& prevSink) {
  g.shuttingDown.store(true);

  if (g.startupComplete && g.loop && g.loopStarted) {
    pw_thread_loop_lock(g.loop);

    const bool currentIsFxsound =
        g.defaultSinkName == kFxNodeName;

    const std::string previous =
        prevSink.empty() ? g.prevSink : prevSink;

    pw_thread_loop_unlock(g.loop);

    if (currentIsFxsound)
      pwRestorePrevious(previous, true);
  }

  releasePipeWireResources();
}

bool pwStartup(const std::string& prevSink, int bufferMs) {
  if (g.startupComplete)
    return true;

  try {
    if (initialisePipeWire(prevSink, bufferMs))
      return true;
  } catch (...) {
    fprintf(stderr, "[pw] Exception during startup\\n");
  }

  releasePipeWireResources();
  return false;
}

bool pwConnectedAndSinkReady() {
  if (!g.loop || !g.core) return false;

  pw_thread_loop_lock(g.loop);

  bool ready = false;

  if (g.coreConnected.load(std::memory_order_acquire) &&
      !g.shuttingDown.load(std::memory_order_acquire) &&
      g.fxsoundNodeId != 0 &&
      !g.realNodeName.empty() &&
      g.capStream != nullptr &&
      g.playStream != nullptr &&
      findSinkByNodeName(g.realNodeName) != nullptr) {

    const auto captureState =
        pw_stream_get_state(g.capStream, nullptr);

    const auto playbackState =
        pw_stream_get_state(g.playStream, nullptr);

    const auto streamReady = [](pw_stream_state state) {
      return state == PW_STREAM_STATE_PAUSED ||
             state == PW_STREAM_STATE_STREAMING;
    };

    ready = streamReady(captureState) &&
            streamReady(playbackState);
  }

  pw_thread_loop_unlock(g.loop);

  return ready;
}

std::vector<PwDevice> pwListSinks() {
  std::vector<PwDevice> out;
  if (!g.loop) return out;
  pw_thread_loop_lock(g.loop);
  for (auto& entry : g.sinks) {
    if (entry.second.nodeName == kFxNodeName) continue;  // never list fxsound as an output
    PwDevice d;
    d.nodeName = entry.second.nodeName;
    d.description = entry.second.description;
    d.isDefault = (entry.second.nodeName == g.defaultSinkName);
    d.isFxsound = false;
    out.push_back(d);
  }
  pw_thread_loop_unlock(g.loop);
  return out;
}

bool pwSetOutput(const std::string& nodeName) {
  if (nodeName.empty() || nodeName == kFxNodeName) return false;  // never feedback
  if (!g.loop) return false;
  pw_thread_loop_lock(g.loop);
  if (nodeName == g.realNodeName && g.playStream != nullptr) {
    pw_thread_loop_unlock(g.loop);
    return true;
  }

  SinkInfo* s = findSinkByNodeName(nodeName);
  if (!s) { pw_thread_loop_unlock(g.loop); return false; }

  const auto previous = g.realNodeName;

  const bool previousReady =
      g.playStream != nullptr &&
      findSinkByNodeName(previous) != nullptr &&
      (pw_stream_get_state(g.playStream, nullptr) ==
           PW_STREAM_STATE_STREAMING ||
       pw_stream_get_state(g.playStream, nullptr) ==
           PW_STREAM_STATE_PAUSED);

  g.realNodeName = nodeName;

  flushBuffersInternal();
  bool ok = makePlaybackStream();

  if (ok && previousReady && previous != nodeName)
    g.previousOutputName = previous;
  pw_thread_loop_unlock(g.loop);
  if (g_verbose) printf("[pw] output switched to '%s' (%s)\n", nodeName.c_str(), ok ? "ok" : "FAILED");
  return ok;
}

std::string pwGetSelectedOutput() {
  if (!g.loop) return "";
  pw_thread_loop_lock(g.loop);
  std::string name = g.realNodeName;
  pw_thread_loop_unlock(g.loop);
  return name;
}

std::string pwGetDefaultOutput() {
  if (!g.loop) return "";
  PwLoopLock lock(g.loop);
  return g.defaultSinkName;
}

bool pwSetDefaultFxsound() {
  if (!g.loop) return false;
  pw_thread_loop_lock(g.loop);
  bool ok = setDefaultMeta(kFxNodeName);
  if (!ok) setDefaultViaWpctl(kFxNodeName);
  pw_thread_loop_unlock(g.loop);
  return ok;
}

bool pwRestorePrevious(const std::string& prevSink, bool currentIsFxsound) {
  if (!currentIsFxsound) return true;  // never overwrite the user's own choice
  if (!g.loop) return false;
  std::string target = prevSink.empty() ? g.prevSink : prevSink;
  if (target.empty() || target == kFxNodeName) {
    target = g.realNodeName;
  }
  if (target.empty() || target == kFxNodeName) {
    for (auto& entry : g.sinks) {
      if (entry.second.nodeName != kFxNodeName && !entry.second.isVirtual) { target = entry.second.nodeName; break; }
    }
    if (target.empty() || target == kFxNodeName) {
      for (auto& entry : g.sinks) {
        if (entry.second.nodeName != kFxNodeName) { target = entry.second.nodeName; break; }
      }
    }
  }
  pw_thread_loop_lock(g.loop);
  bool ok = true;
  if (!target.empty()) {
    ok = setDefaultMeta(target);
    if (!ok) setDefaultViaWpctl(target);
  }
  pw_thread_loop_unlock(g.loop);
  if (g_verbose) printf("[pw] restore default -> '%s' (%s)\n", target.c_str(), ok ? "meta" : "wpctl/skip");
  return ok;
}

void pwMirrorVolumeTick() {
  // Volume sync is event-driven on the PipeWire control loop.
}

void pwFlushBuffers() {
  flushBuffersInternal();
}

size_t pwCaptureRead(float* dst, size_t maxFrames) {
  consumeFlushRequest(
      g_capFlushRequested, g_capW, g_capR);
  return ring_pop(g_capRing, g_capW, g_capR, dst, maxFrames);
}

size_t pwPlaybackWrite(const float* src, size_t frames) {
  size_t n = ring_push(g_playRing, g_playW, g_playR, src, frames);
  if (n < frames) g_drift.corrections.fetch_add(1, std::memory_order_relaxed);  // playback ring full -> drop surplus
  return n;
}

void pwSetFxsoundMuted(bool m) { g_muted.store(m); }
bool pwIsFxsoundMuted() { return g_muted.load(); }

void sndDevicesPwPlaceholder() {}
}  // namespace fxsound_linux

#else  // !__linux__ — parse-only stub; never compiled on Windows.
#include "sndDevices_pw.h"
namespace fxsound_linux {
void sndDevicesPwPlaceholder() {}
}  // namespace fxsound_linux
#endif
