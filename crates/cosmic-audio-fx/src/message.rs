// SPDX-License-Identifier: AGPL-3.0-or-later

use cosmic_audio_core::{AudioStatus, DeviceList, Effect, Preset, Spectrum};

#[derive(Debug, Clone)]
pub struct Snapshot {
    pub status: AudioStatus,
    pub presets: Vec<Preset>,
    pub devices: DeviceList,
    pub device_error: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineAction {
    Restart,
    Quit,
}

#[derive(Debug, Clone)]
pub enum Message {
    TogglePower,
    SetAutoRoute(bool),
    StartEngine,
    EngineActionRequested(EngineAction),
    EngineActionFinished(EngineAction, Result<(), String>),
    OpenSettings,
    LoadLoginPreference,
    SetLoginPreference(bool),
    LoginPreferenceLoaded(Result<bool, String>),
    CloseSettings,
    SettingsPageSelected(SettingsPage),
    Tick,
    SpectrumTick,
    SpectrumLoaded(Result<Spectrum, String>),
    SelectPreset(String),
    SelectDevice(String),
    EffectChanged(Effect, f32),
    EqualizerGainChanged(usize, usize, f32),
    EqualizerBandChanged(usize, usize, f32, f32),
    EqualizerResolutionChanged(usize),
    EqualizerRedraw,
    ResetEqualizer,
    Loaded(Result<Snapshot, String>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsPage {
    General,
    Audio,
    Equalizer,
    Appearance,
    Updates,
    Support,
    About,
}

impl SettingsPage {
    pub const ALL: [Self; 7] = [
        Self::General,
        Self::Audio,
        Self::Equalizer,
        Self::Appearance,
        Self::Updates,
        Self::Support,
        Self::About,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Audio => "Audio",
            Self::Equalizer => "Equalizer",
            Self::Appearance => "Appearance",
            Self::Updates => "Updates",
            Self::Support => "Support",
            Self::About => "About",
        }
    }
}
