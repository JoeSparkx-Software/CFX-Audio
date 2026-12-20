// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::appearance::{Appearance, Motion};
use crate::update_preferences::{CheckOutcome, UpdatePreferences};
use crate::updates::UpdateChannel;

use cfx_audio_core::{AudioStatus, DeviceList, Effect, Preset, Spectrum};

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
pub enum PresetAction {
    Create(String),
    Update(String),
    Rename(String, String),
    Delete(String),
}

#[derive(Debug, Clone)]
pub enum Message {
    OpenProjectLink(crate::links::ProjectLink),
    ProjectLinkOpened(Result<(), String>),
    TogglePower,
    CheckUpdates,
    SetUpdateChannel(UpdateChannel),
    UpdatesChecked(Result<CheckOutcome, String>),
    SetAutomaticUpdates(bool),
    UpdatePreferencesSaved(Result<UpdatePreferences, String>),
    OpenUpdates,
    OpenReleasePage,
    ReleasePageOpened(Result<(), String>),
    SetColorTheme(cfx_ui_theme::ColorTheme),
    SetVisualizer(bool),
    SetMotion(Motion),
    SetRenderer(crate::renderer::RendererMode),
    DismissCompatibilityNotice,
    ResetAppearance,
    AppearanceSaved(Result<Appearance, String>),
    SetAutoRoute(bool),
    StartEngine,
    EngineActionRequested(EngineAction),
    EngineActionFinished(EngineAction, Result<(), String>),
    RefreshApplets,
    StartApplet,
    StopApplet,
    AppletPanelSelected(String),
    AppletProviderSelected(String),
    AppletsLoaded(Result<crate::applet_management::AppletState, String>),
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
    OpenPresetManager,
    PresetNameChanged(String),
    RequestPresetAction(PresetAction),
    ConfirmPresetAction,
    CancelPresetAction,
    PresetActionFinished(Result<Snapshot, String>),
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
    Presets,
    Equalizer,
    Appearance,
    Applets,
    Updates,
    Support,
    About,
}

impl SettingsPage {
    pub const ALL: [Self; 9] = [
        Self::General,
        Self::Audio,
        Self::Presets,
        Self::Equalizer,
        Self::Appearance,
        Self::Applets,
        Self::Updates,
        Self::Support,
        Self::About,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Audio => "Audio",
            Self::Presets => "Presets",
            Self::Equalizer => "Equalizer",
            Self::Appearance => "Appearance",
            Self::Applets => "Applets",
            Self::Updates => "Updates",
            Self::Support => "Support",
            Self::About => "About",
        }
    }
}
