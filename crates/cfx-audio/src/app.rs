// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::appearance::Appearance;
use crate::applet_management::{self, AppletOperation, AppletState};
use crate::message::{EngineAction, Message, PresetAction, SettingsPage, Snapshot};
use crate::spectrum::SpectrumState;
use crate::update_preferences::UpdatePreferences;
use crate::updates::{self, UpdateReport};
use crate::views;

use cosmic::app::Task;
use cosmic::prelude::*;
use cosmic::{Core, executor, iced};

use cfx_audio_core::{
    AudioClient, AudioError, AudioStatus, DeviceList, Effect, EngineService, EqualizerResolution,
    Preset,
};

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

const UPDATE_INTERVAL: Duration = Duration::from_millis(33);
const REFRESH_INTERVAL: Duration = Duration::from_secs(1);

#[derive(Debug, Clone)]
enum Operation {
    Connect,
    Refresh,
    Power(bool),
    AutoRoute(bool),
    Preset(String),
    ManagePreset(PresetAction),
    Device(String),
    Effects(Vec<(Effect, f32)>),
    EqualizerBands {
        count: usize,
        gains: Vec<(usize, f32)>,
        frequencies: Vec<(usize, f32)>,
    },
    EqualizerResolution(EqualizerResolution),
    ResetEqualizer,
}

pub struct App {
    core: Core,

    pub status: Option<AudioStatus>,
    pub presets: Vec<Preset>,
    pub devices: DeviceList,
    pub effect_values: [f32; 5],
    pub spectrum: SpectrumState,
    pub appearance: Appearance,
    pub compatibility_notice: bool,
    pub appearance_busy: bool,
    pub appearance_locked: bool,
    pub appearance_error: Option<String>,

    pub update_preferences: UpdatePreferences,
    pub update_preferences_busy: bool,
    pub update_preferences_locked: bool,
    pub update_preferences_error: Option<String>,
    pub update_report: Option<UpdateReport>,
    pub update_busy: bool,
    pub update_error: Option<String>,

    pub busy: bool,
    pub starting_engine: bool,
    pub engine_action: Option<EngineAction>,
    pub engine_action_error: Option<String>,
    pending_start_engine: bool,
    pub error: Option<String>,

    pub settings_open: bool,
    pub project_link_error: Option<String>,
    pub project_link_busy: bool,
    pub login_enabled: Option<bool>,
    pub login_busy: bool,
    pub login_error: Option<String>,
    pub settings_page: SettingsPage,
    pub applets: Option<AppletState>,
    pub applets_busy: bool,
    pub applets_error: Option<String>,
    pub applet_panel: Option<String>,
    pub applet_provider: Option<String>,

    pub preset_name: String,
    pub preset_confirmation: Option<PresetAction>,
    pub preset_working: bool,
    pub preset_feedback: Option<String>,
    pending_preset_action: Option<PresetAction>,

    pending_power: Option<bool>,
    pending_auto_route: Option<bool>,
    pending_device: Option<String>,
    pending_effects: [Option<f32>; 5],
    pending_eq_gains: BTreeMap<usize, f32>,
    pending_eq_frequencies: BTreeMap<usize, f32>,
    pending_eq_resolution: Option<EqualizerResolution>,
    pending_eq_reset: bool,
    last_refresh: Instant,
}

impl cosmic::Application for App {
    type Executor = executor::Default;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = "io.github.JoeSparkx_Software.CFXAudio";

    fn header_start(&self) -> Vec<Element<'_, Message>> {
        let logo = cosmic::widget::icon::from_svg_bytes(
            self.appearance.color_theme.logo_svg().into_bytes(),
        );

        vec![cosmic::widget::icon(logo).size(28).into()]
    }

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, _flags: Self::Flags) -> (Self, Task<Message>) {
        let (appearance, appearance_error) =
            match Appearance::path().and_then(|path| Appearance::load(&path)) {
                Ok(preferences) => (preferences, None),
                Err(error) => (Appearance::default(), Some(error.to_string())),
            };

        let appearance_locked = appearance_error.is_some();

        let (update_preferences, update_preferences_error) =
            match UpdatePreferences::path().and_then(|path| UpdatePreferences::load(&path)) {
                Ok(preferences) => (preferences, None),
                Err(error) => (UpdatePreferences::default(), Some(error.to_string())),
            };

        let update_preferences_locked = update_preferences_error.is_some();

        let update_report = update_preferences.cached_report();

        let mut app = Self {
            core,
            status: None,
            presets: Vec::new(),
            devices: DeviceList::default(),
            effect_values: [0.0; 5],
            spectrum: SpectrumState::default(),
            appearance,
            compatibility_notice: crate::renderer::compatibility_notice(),
            appearance_busy: false,
            appearance_locked,
            update_preferences,
            update_preferences_busy: false,
            update_preferences_locked,
            update_preferences_error,
            update_report,
            update_busy: false,
            update_error: None,
            appearance_error,
            busy: false,
            starting_engine: false,
            engine_action: None,
            engine_action_error: None,
            pending_start_engine: false,
            error: None,
            settings_open: false,
            project_link_error: None,
            project_link_busy: false,
            login_enabled: None,
            login_busy: false,
            login_error: None,
            settings_page: SettingsPage::General,
            applets: None,
            applets_busy: false,
            applets_error: None,
            applet_panel: None,
            applet_provider: None,
            preset_name: String::new(),
            preset_confirmation: None,
            preset_working: false,
            preset_feedback: None,
            pending_preset_action: None,
            pending_power: None,
            pending_auto_route: None,
            pending_device: None,
            pending_effects: [None; 5],
            pending_eq_gains: BTreeMap::new(),
            pending_eq_frequencies: BTreeMap::new(),
            pending_eq_resolution: None,
            pending_eq_reset: false,
            last_refresh: Instant::now(),
        };

        app.set_header_title("CFX Audio Control Centre".into());

        let title_task = if let Some(id) = app.core.main_window_id() {
            app.set_window_title("CFX Audio Control Centre".into(), id)
        } else {
            Task::none()
        };

        let load_task = app.execute(Operation::Connect);

        let update_task =
            if !app.update_preferences_locked && app.update_preferences.automatic_due() {
                app.check_updates()
            } else {
                Task::none()
            };

        (app, Task::batch([title_task, load_task, update_task]))
    }

    fn subscription(&self) -> iced::Subscription<Message> {
        let controls = if !self.busy
            && (self.engine_action.is_some()
                || self.pending_power.is_some()
                || self.pending_preset_action.is_some()
                || self.pending_auto_route.is_some()
                || self.pending_device.is_some()
                || self.pending_effects.iter().any(Option::is_some)
                || !self.pending_eq_gains.is_empty()
                || !self.pending_eq_frequencies.is_empty()
                || self.pending_eq_resolution.is_some()
                || self.pending_eq_reset)
        {
            iced::time::every(UPDATE_INTERVAL).map(|_| Message::Tick)
        } else {
            iced::time::every(REFRESH_INTERVAL).map(|_| Message::Tick)
        };

        if self.appearance.visualizer && !self.settings_open && self.status.is_some() {
            iced::Subscription::batch([
                controls,
                iced::time::every(self.appearance.motion.frame_interval())
                    .map(|_| Message::SpectrumTick),
            ])
        } else {
            controls
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Loaded(result) => {
                let was_starting = self.starting_engine;
                self.starting_engine = false;
                self.busy = false;
                self.last_refresh = Instant::now();

                match result {
                    Ok(mut snapshot) => {
                        let layout_changed = self.status.as_ref().is_some_and(|previous| {
                            previous.equalizer.num_bands != snapshot.status.equalizer.num_bands
                                || previous.preset != snapshot.status.preset
                        });

                        if layout_changed || !snapshot.status.power {
                            self.pending_eq_gains.clear();
                            self.pending_eq_frequencies.clear();
                        }

                        // Preserve newer edits over older IPC responses.
                        for band in &mut snapshot.status.equalizer.bands {
                            if let Some(gain) = self.pending_eq_gains.get(&band.index) {
                                band.gain = *gain;
                            }

                            if let Some(frequency) = self.pending_eq_frequencies.get(&band.index) {
                                band.frequency = *frequency;
                            }
                        }

                        for (index, effect) in Effect::ALL.iter().enumerate() {
                            self.effect_values[index] = self.pending_effects[index]
                                .unwrap_or_else(|| snapshot.status.effects.get(*effect));
                        }

                        if !snapshot.status.power {
                            self.pending_effects = [None; 5];
                            self.pending_eq_gains.clear();
                            self.pending_eq_frequencies.clear();
                        }

                        self.status = Some(snapshot.status);
                        self.presets = snapshot.presets;
                        self.devices = snapshot.devices;
                        self.error = snapshot.device_error;
                    }

                    Err(error) => {
                        if was_starting || self.status.is_some() || self.error.is_none() {
                            self.error = Some(error);
                        }

                        self.status = None;
                        self.spectrum.clear();

                        if self.pending_preset_action.take().is_some() {
                            self.preset_working = false;
                            self.preset_feedback = Some("Audio engine disconnected".into());
                        }

                        self.preset_confirmation = None;
                        self.presets.clear();
                        self.devices = DeviceList::default();
                        self.pending_device = None;
                        self.pending_power = None;
                        self.pending_auto_route = None;
                        self.pending_eq_resolution = None;
                        self.pending_eq_reset = false;
                        self.pending_effects = [None; 5];
                        self.pending_eq_gains.clear();
                        self.pending_eq_frequencies.clear();
                    }
                }

                Task::none()
            }

            Message::EngineActionRequested(action) => {
                if self.engine_action.is_some() || self.starting_engine {
                    return Task::none();
                }

                self.engine_action = Some(action);
                self.engine_action_error = None;

                self.tick()
            }

            Message::EngineActionFinished(action, result) => {
                self.busy = false;
                self.engine_action = None;

                match result {
                    Ok(()) if action == EngineAction::Quit => {
                        self.status = None;
                        self.spectrum.clear();

                        if let Some(id) = self.core.main_window_id() {
                            return cosmic::iced::window::close(id);
                        }

                        Task::none()
                    }

                    Ok(()) => {
                        self.engine_action_error = None;
                        self.execute(Operation::Refresh)
                    }

                    Err(error) => {
                        self.engine_action_error = Some(error);
                        self.execute(Operation::Refresh)
                    }
                }
            }

            Message::StartEngine => {
                if self.status.is_some() || self.starting_engine {
                    return Task::none();
                }

                if self.busy {
                    self.pending_start_engine = true;
                    Task::none()
                } else {
                    self.execute(Operation::Connect)
                }
            }

            Message::SetColorTheme(color_theme) => {
                let mut preferences = self.appearance;
                preferences.color_theme = color_theme;
                self.save_appearance(preferences)
            }

            Message::SetVisualizer(enabled) => {
                let mut preferences = self.appearance;
                preferences.visualizer = enabled;
                self.save_appearance(preferences)
            }

            Message::DismissCompatibilityNotice => {
                self.compatibility_notice = false;
                Task::none()
            }

            Message::SetRenderer(renderer) => {
                let mut preferences = self.appearance;
                preferences.renderer = renderer;
                self.save_appearance(preferences)
            }

            Message::SetMotion(motion) => {
                let mut preferences = self.appearance;
                preferences.motion = motion;
                self.save_appearance(preferences)
            }

            Message::ResetAppearance => self.save_appearance(Appearance::default()),

            Message::AppearanceSaved(result) => {
                self.appearance_busy = false;

                match result {
                    Ok(preferences) => {
                        let theme_changed = self.appearance.color_theme != preferences.color_theme;

                        self.appearance = preferences;
                        self.appearance_error = None;
                        self.spectrum.clear();

                        if theme_changed {
                            return cosmic::command::set_theme(crate::theme::application_theme(
                                self.appearance.color_theme,
                            ));
                        }
                    }

                    Err(error) => {
                        self.appearance_error = Some(error);
                    }
                }

                Task::none()
            }

            Message::SetUpdateChannel(channel) => {
                let mut preferences = self.update_preferences.clone();

                preferences.set_channel(channel);

                self.save_update_preferences(preferences)
            }

            Message::SetAutomaticUpdates(enabled) => {
                let mut preferences = self.update_preferences.clone();

                preferences.automatic = enabled;

                self.save_update_preferences(preferences)
            }

            Message::UpdatePreferencesSaved(result) => {
                self.update_preferences_busy = false;

                match result {
                    Ok(preferences) => {
                        self.update_report = preferences.cached_report();

                        self.update_preferences = preferences;
                        self.update_preferences_error = None;
                        self.update_error = None;
                    }

                    Err(error) => {
                        self.update_preferences_error = Some(error);
                    }
                }

                Task::none()
            }

            Message::OpenUpdates => {
                self.settings_open = true;
                self.settings_page = SettingsPage::Updates;
                self.preset_confirmation = None;
                self.spectrum.clear();

                Task::none()
            }

            Message::CheckUpdates => self.check_updates(),

            Message::UpdatesChecked(result) => {
                self.update_busy = false;

                match result {
                    Ok(outcome) => {
                        self.update_preferences = outcome.preferences;

                        if !self.update_preferences_locked {
                            self.update_preferences_error = outcome.persistence_error;
                        }

                        match outcome.report {
                            Ok(report) => {
                                self.update_report = Some(report);
                                self.update_error = None;
                            }

                            Err(error) => {
                                self.update_error = Some(error);
                            }
                        }
                    }

                    Err(error) => {
                        self.update_error = Some(error);
                    }
                }

                Task::none()
            }

            Message::OpenReleasePage => {
                let release = self
                    .update_report
                    .as_ref()
                    .and_then(|report| report.latest.clone());

                cosmic::iced::Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || updates::open_release(release))
                            .await
                            .map_err(|error| error.to_string())
                            .and_then(|result| result)
                    },
                    |result| cosmic::Action::App(Message::ReleasePageOpened(result)),
                )
            }

            Message::ReleasePageOpened(result) => {
                if let Err(error) = result {
                    self.update_error = Some(error);
                }

                Task::none()
            }

            Message::OpenProjectLink(link) => {
                if self.project_link_busy {
                    return Task::none();
                }

                self.project_link_error = None;
                self.project_link_busy = true;

                cosmic::iced::Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || link.open())
                            .await
                            .map_err(|error| error.to_string())
                            .and_then(|result| result)
                    },
                    |result| cosmic::Action::App(Message::ProjectLinkOpened(result)),
                )
            }

            Message::ProjectLinkOpened(result) => {
                self.project_link_busy = false;

                if let Err(error) = result {
                    self.project_link_error = Some(error);
                }

                Task::none()
            }

            Message::Tick => self.tick(),

            Message::SpectrumTick => self.spectrum_tick(),

            Message::SpectrumLoaded(result) => {
                self.spectrum.busy = false;

                if !self.appearance.visualizer || self.settings_open || self.status.is_none() {
                    self.spectrum.clear();
                    return Task::none();
                }

                match result {
                    Ok(spectrum) => {
                        self.spectrum.receive(spectrum);
                    }

                    Err(_) => {
                        self.spectrum.unavailable();
                    }
                }

                Task::none()
            }

            Message::OpenPresetManager => {
                self.settings_open = true;
                self.settings_page = SettingsPage::Presets;
                self.preset_confirmation = None;
                self.preset_feedback = None;
                self.spectrum.clear();

                Task::none()
            }

            Message::PresetNameChanged(name) => {
                self.preset_name = name;
                self.preset_feedback = None;
                Task::none()
            }

            Message::RequestPresetAction(action) => {
                if self.preset_working || self.status.is_none() {
                    return Task::none();
                }

                if matches!(&action, PresetAction::Update(_) | PresetAction::Delete(_)) {
                    self.preset_confirmation = Some(action);
                    Task::none()
                } else {
                    self.queue_preset_action(action)
                }
            }

            Message::ConfirmPresetAction => {
                if let Some(action) = self.preset_confirmation.take() {
                    return self.queue_preset_action(action);
                }

                Task::none()
            }

            Message::CancelPresetAction => {
                self.preset_confirmation = None;
                Task::none()
            }

            Message::PresetActionFinished(result) => {
                self.preset_working = false;

                match result {
                    Ok(snapshot) => {
                        self.preset_name.clear();
                        self.preset_feedback = Some("Preset library updated".into());
                        self.update(Message::Loaded(Ok(snapshot)))
                    }

                    Err(error) => {
                        self.busy = false;
                        self.preset_feedback = Some(error);
                        self.execute(Operation::Refresh)
                    }
                }
            }

            Message::RefreshApplets => self.manage_applets(AppletOperation::Refresh),

            Message::StartApplet => match self.applet_panel.clone() {
                Some(panel) => self.manage_applets(AppletOperation::Start(panel)),
                None => Task::none(),
            },

            Message::StopApplet => self.manage_applets(AppletOperation::Stop),

            Message::AppletProviderSelected(id) => {
                if !self.applets_busy
                    && self.applets.as_ref().is_some_and(|state| {
                        state.providers.iter().any(|provider| provider.id == id)
                    })
                {
                    self.applet_provider = Some(id);
                }

                Task::none()
            }

            Message::AppletPanelSelected(panel) => {
                self.applet_panel = Some(panel);
                Task::none()
            }

            Message::AppletsLoaded(result) => {
                self.applets_busy = false;

                match result {
                    Ok(state) => {
                        if !self
                            .applet_panel
                            .as_ref()
                            .is_some_and(|name| state.panels.contains(name))
                        {
                            self.applet_panel = state
                                .registered
                                .first()
                                .or_else(|| state.panels.first())
                                .cloned();
                        }

                        if !self.applet_provider.as_ref().is_some_and(|id| {
                            state.providers.iter().any(|provider| &provider.id == id)
                        }) {
                            self.applet_provider = state
                                .providers
                                .iter()
                                .find(|provider| {
                                    provider.installed
                                        && provider.compatible(&state.desktop, &state.session)
                                })
                                .or_else(|| state.providers.first())
                                .map(|provider| provider.id.clone());
                        }

                        self.applets = Some(state);
                        self.applets_error = None;
                    }
                    Err(error) => {
                        self.applets = None;
                        self.applets_error = Some(error);
                    }
                }

                Task::none()
            }

            Message::OpenSettings => {
                self.settings_open = true;
                self.spectrum.clear();
                self.load_login_preference(None)
            }

            Message::LoadLoginPreference => self.load_login_preference(None),

            Message::SetLoginPreference(enabled) => self.load_login_preference(Some(enabled)),

            Message::LoginPreferenceLoaded(result) => {
                self.login_busy = false;

                match result {
                    Ok(enabled) => {
                        self.login_enabled = Some(enabled);
                        self.login_error = None;
                    }

                    Err(error) => {
                        self.login_enabled = None;
                        self.login_error = Some(error);
                    }
                }

                Task::none()
            }

            Message::CloseSettings => {
                if self.engine_action.is_some() || self.preset_working {
                    return Task::none();
                }

                self.settings_open = false;
                self.preset_confirmation = None;
                Task::none()
            }

            Message::SettingsPageSelected(page) => {
                if self.preset_working {
                    return Task::none();
                }

                self.preset_confirmation = None;
                self.settings_page = page;

                match page {
                    SettingsPage::General => self.load_login_preference(None),
                    SettingsPage::Applets => self.manage_applets(AppletOperation::Refresh),
                    _ => Task::none(),
                }
            }

            Message::SetAutoRoute(enabled) => {
                if self.status.is_some() && self.engine_action.is_none() {
                    self.pending_auto_route = Some(enabled);
                    return self.tick();
                }

                Task::none()
            }

            Message::TogglePower => {
                if let Some(status) = &self.status {
                    let current = self.pending_power.unwrap_or(status.power);

                    let desired = !current;

                    self.pending_effects = [None; 5];
                    self.pending_eq_gains.clear();
                    self.pending_eq_frequencies.clear();

                    if self.busy {
                        self.pending_power = Some(desired);
                    } else {
                        self.pending_power = None;
                        return self.execute(Operation::Power(desired));
                    }
                }

                Task::none()
            }

            Message::SelectPreset(name)
                if !self.busy && self.presets.iter().any(|p| p.name == name) =>
            {
                self.pending_effects = [None; 5];
                self.pending_eq_gains.clear();
                self.pending_eq_frequencies.clear();

                self.execute(Operation::Preset(name))
            }

            Message::SelectDevice(id) => {
                if self.status.is_some()
                    && self.devices.devices.iter().any(|device| device.id == id)
                {
                    self.pending_device = Some(id);

                    if !self.busy {
                        return self.tick();
                    }
                }

                Task::none()
            }

            Message::EqualizerRedraw => Task::none(),

            Message::EqualizerResolutionChanged(count) => {
                if self.status.as_ref().is_some_and(|s| s.power)
                    && let Some(resolution) = EqualizerResolution::ALL
                        .into_iter()
                        .find(|r| r.count() == count)
                {
                    self.pending_eq_gains.clear();
                    self.pending_eq_frequencies.clear();
                    self.pending_eq_resolution = Some(resolution);
                }

                Task::none()
            }

            Message::EqualizerBandChanged(count, index, gain, frequency) => {
                if gain.is_finite()
                    && frequency.is_finite()
                    && (-12.0..=12.0).contains(&gain)
                    && self.pending_eq_resolution.is_none()
                    && let Some(status) = &mut self.status
                    && status.power
                    && status.equalizer.num_bands == count
                    && let Some(band) = status
                        .equalizer
                        .bands
                        .iter_mut()
                        .find(|band| band.index == index)
                    && band.min_frequency <= band.max_frequency
                {
                    let frequency = frequency.clamp(band.min_frequency, band.max_frequency);

                    if (band.gain - gain).abs() >= 0.05 {
                        band.gain = gain;
                        self.pending_eq_gains.insert(index, gain);
                    }

                    if (band.frequency - frequency).abs() >= 0.05 {
                        band.frequency = frequency;
                        self.pending_eq_frequencies.insert(index, frequency);
                    }

                    status.modified = true;
                }

                Task::none()
            }

            Message::EqualizerGainChanged(count, index, gain) => {
                if gain.is_finite()
                    && (-12.0..=12.0).contains(&gain)
                    && let Some(status) = &mut self.status
                    && status.power
                    && status.equalizer.num_bands == count
                    && let Some(band) = status
                        .equalizer
                        .bands
                        .iter_mut()
                        .find(|band| band.index == index)
                {
                    band.gain = gain;
                    status.modified = true;

                    self.pending_eq_gains.insert(index, gain);
                }

                Task::none()
            }

            Message::ResetEqualizer => {
                if self.status.as_ref().is_some_and(|s| s.power) {
                    self.pending_eq_gains.clear();
                    self.pending_eq_frequencies.clear();
                    self.pending_eq_reset = true;
                }

                Task::none()
            }

            Message::EffectChanged(effect, value) => {
                if self.status.as_ref().is_some_and(|status| status.power)
                    && value.is_finite()
                    && (0.0..=10.0).contains(&value)
                    && let Some(index) = Effect::ALL.iter().position(|item| *item == effect)
                {
                    self.effect_values[index] = value;
                    self.pending_effects[index] = Some(value);
                }

                Task::none()
            }

            _ => Task::none(),
        }
    }

    fn dialog(&self) -> Option<Element<'_, Message>> {
        if !self.compatibility_notice {
            return None;
        }

        Some(
            cosmic::widget::dialog()
                .title("Software compatibility mode activated")
                .body(
                    "CFX Audio has detected an X11 desktop session and automatically selected software OpenGL to improve graphical compatibility.\n\nYou can change this in Settings → Appearance → Graphics renderer. Restart the application to apply your selection.\n\nBackground audio processing is unaffected."
                )
                .primary_action(
                    crate::theme::suggested_button("OK")
                        .on_press(Message::DismissCompatibilityNotice),
                )
                .into()
        )
    }

    fn view(&self) -> Element<'_, Message> {
        views::main_view(self)
    }
}

impl App {
    fn save_update_preferences(&mut self, preferences: UpdatePreferences) -> Task<Message> {
        if self.update_busy || self.update_preferences_busy || self.update_preferences_locked {
            return Task::none();
        }

        self.update_preferences_busy = true;

        cosmic::iced::Task::perform(
            async move {
                tokio::task::spawn_blocking(move || {
                    preferences.save(&UpdatePreferences::path()?)?;

                    Ok::<UpdatePreferences, std::io::Error>(preferences)
                })
                .await
                .map_err(|error| error.to_string())
                .and_then(|result| result.map_err(|error| error.to_string()))
            },
            |result| cosmic::Action::App(Message::UpdatePreferencesSaved(result)),
        )
    }

    fn check_updates(&mut self) -> Task<Message> {
        if self.update_busy || self.update_preferences_busy {
            return Task::none();
        }

        self.update_busy = true;
        self.update_error = None;
        let preferences = self.update_preferences.clone();
        let persist = !self.update_preferences_locked;

        cosmic::iced::Task::perform(
            async move {
                tokio::task::spawn_blocking(move || preferences.check_and_record(persist))
                    .await
                    .map_err(|error| error.to_string())
            },
            |result| cosmic::Action::App(Message::UpdatesChecked(result)),
        )
    }

    fn save_appearance(&mut self, preferences: Appearance) -> Task<Message> {
        if self.appearance_busy || self.appearance_locked {
            return Task::none();
        }

        self.appearance_busy = true;
        self.appearance_error = None;

        cosmic::iced::Task::perform(
            async move {
                tokio::task::spawn_blocking(move || {
                    let path = Appearance::path()?;
                    preferences.save(&path)?;
                    Ok::<Appearance, std::io::Error>(preferences)
                })
                .await
                .map_err(|error| error.to_string())
                .and_then(|result| result.map_err(|error| error.to_string()))
            },
            |result| cosmic::Action::App(Message::AppearanceSaved(result)),
        )
    }

    fn queue_preset_action(&mut self, action: PresetAction) -> Task<Message> {
        if self.preset_working || self.status.is_none() || self.engine_action.is_some() {
            return Task::none();
        }

        self.preset_feedback = None;
        self.preset_working = true;
        self.pending_preset_action = Some(action);

        self.tick()
    }

    fn manage_applets(&mut self, operation: AppletOperation) -> Task<Message> {
        if !matches!(&operation, AppletOperation::Refresh)
            && self.applet_provider.as_deref() != Some(applet_management::APPLET_ID)
        {
            return Task::none();
        }

        if self.applets_busy {
            return Task::none();
        }

        self.applets_busy = true;
        self.applets_error = None;

        cosmic::iced::Task::perform(
            async move {
                tokio::task::spawn_blocking(move || applet_management::execute(operation))
                    .await
                    .map_err(|error| error.to_string())
                    .and_then(|result| result)
            },
            |result| cosmic::Action::App(Message::AppletsLoaded(result)),
        )
    }

    fn load_login_preference(&mut self, desired: Option<bool>) -> Task<Message> {
        if self.login_busy {
            return Task::none();
        }

        self.login_busy = true;
        self.login_error = None;

        cosmic::iced::Task::perform(
            async move {
                tokio::task::spawn_blocking(move || match desired {
                    Some(enabled) => EngineService::set_start_at_login(enabled),
                    None => EngineService::start_at_login(),
                })
                .await
                .map_err(|error| error.to_string())
                .and_then(|result| result.map_err(|error| error.to_string()))
            },
            |result| cosmic::Action::App(Message::LoginPreferenceLoaded(result)),
        )
    }

    fn spectrum_tick(&mut self) -> Task<Message> {
        if !self.appearance.visualizer || self.settings_open || self.status.is_none() {
            return Task::none();
        }

        let now = Instant::now();

        self.spectrum.animate(now);

        if !self
            .spectrum
            .should_request(now, self.appearance.motion.request_interval())
        {
            return Task::none();
        }

        self.spectrum.busy = true;
        self.spectrum.last_request = Some(now);

        cosmic::iced::Task::perform(
            async move {
                tokio::task::spawn_blocking(move || {
                    let client = AudioClient::new()?;
                    client.spectrum()
                })
                .await
                .map_err(|error| error.to_string())
                .and_then(|result| result.map_err(|error| error.to_string()))
            },
            |result| cosmic::Action::App(Message::SpectrumLoaded(result)),
        )
    }

    fn tick(&mut self) -> Task<Message> {
        if self.busy {
            return Task::none();
        }

        if std::mem::take(&mut self.pending_start_engine) && self.status.is_none() {
            return self.execute(Operation::Connect);
        }

        if let Some(enabled) = self.pending_power.take()
            && self.status.is_some()
        {
            return self.execute(Operation::Power(enabled));
        }

        if self.status.as_ref().is_some_and(|status| status.power)
            && self.pending_effects.iter().any(Option::is_some)
        {
            let mut changes = Vec::new();

            for (index, effect) in Effect::ALL.into_iter().enumerate() {
                if let Some(value) = self.pending_effects[index].take() {
                    changes.push((effect, value));
                }
            }

            return self.execute(Operation::Effects(changes));
        }

        if let Some(resolution) = self.pending_eq_resolution.take()
            && self.status.as_ref().is_some_and(|s| s.power)
        {
            return self.execute(Operation::EqualizerResolution(resolution));
        }

        if self.pending_eq_reset {
            self.pending_eq_reset = false;

            if self.status.as_ref().is_some_and(|s| s.power) {
                self.pending_eq_gains.clear();
                self.pending_eq_frequencies.clear();

                return self.execute(Operation::ResetEqualizer);
            }
        }

        if (!self.pending_eq_gains.is_empty() || !self.pending_eq_frequencies.is_empty())
            && let Some(status) = &self.status
            && status.power
        {
            let count = status.equalizer.num_bands;

            let gains = std::mem::take(&mut self.pending_eq_gains)
                .into_iter()
                .collect();

            let frequencies = std::mem::take(&mut self.pending_eq_frequencies)
                .into_iter()
                .collect();

            return self.execute(Operation::EqualizerBands {
                count,
                gains,
                frequencies,
            });
        }

        if let Some(id) = self.pending_device.take()
            && self.status.is_some()
        {
            return self.execute(Operation::Device(id));
        }

        if let Some(enabled) = self.pending_auto_route.take()
            && self.status.is_some()
        {
            return self.execute(Operation::AutoRoute(enabled));
        }

        if let Some(action) = self.pending_preset_action.take() {
            return self.execute(Operation::ManagePreset(action));
        }

        if let Some(action) = self.engine_action {
            return self.execute_engine_action(action);
        }

        if self.last_refresh.elapsed() >= REFRESH_INTERVAL {
            return self.execute(Operation::Refresh);
        }

        Task::none()
    }

    fn execute_engine_action(&mut self, action: EngineAction) -> Task<Message> {
        self.busy = true;

        cosmic::iced::Task::perform(
            async move {
                tokio::task::spawn_blocking(move || {
                    let client = AudioClient::new()?;

                    match action {
                        EngineAction::Restart => EngineService::restart(&client),
                        EngineAction::Quit => EngineService::stop(&client),
                    }
                })
                .await
                .map_err(|error| error.to_string())
                .and_then(|result| result.map_err(|error| error.to_string()))
            },
            move |result| cosmic::Action::App(Message::EngineActionFinished(action, result)),
        )
    }

    fn execute(&mut self, operation: Operation) -> Task<Message> {
        let managing_preset = matches!(&operation, Operation::ManagePreset(_));

        self.starting_engine = matches!(&operation, Operation::Connect);

        if self.starting_engine {
            self.error = None;
        }

        self.busy = true;

        cosmic::iced::Task::perform(
            async move {
                tokio::task::spawn_blocking(move || Self::perform(operation))
                    .await
                    .map_err(|error| error.to_string())
                    .and_then(|result| result.map_err(|error| error.to_string()))
            },
            move |result| {
                cosmic::Action::App(if managing_preset {
                    Message::PresetActionFinished(result)
                } else {
                    Message::Loaded(result)
                })
            },
        )
    }

    fn perform(operation: Operation) -> Result<Snapshot, AudioError> {
        let client = AudioClient::new()?;

        let mut device_error = None;

        match operation {
            Operation::Connect => {
                EngineService::ensure_running(&client)?;
            }

            Operation::Refresh => {}

            Operation::Device(id) => {
                if let Err(error) = client.set_device(&id) {
                    device_error = Some(error.to_string());
                }
            }

            Operation::AutoRoute(enabled) => {
                if let Err(error) = client.set_auto_route(enabled) {
                    device_error = Some(error.to_string());
                }
            }

            Operation::Power(enabled) => {
                client.set_power(enabled)?;
            }

            Operation::ManagePreset(action) => match action {
                PresetAction::Create(name) => client.create_preset(&name)?,
                PresetAction::Update(name) => client.update_preset(&name)?,
                PresetAction::Rename(name, new_name) => client.rename_preset(&name, &new_name)?,
                PresetAction::Delete(name) => client.delete_preset(&name)?,
            },

            Operation::Preset(name) => {
                client.set_preset(&name)?;
            }

            Operation::Effects(changes) => {
                client.set_effects(&changes)?;
            }

            Operation::EqualizerBands {
                count,
                gains,
                frequencies,
            } => {
                let current = client.status()?;

                if current.power && current.equalizer.num_bands == count {
                    if !frequencies.is_empty() {
                        client.set_band_frequencies(&frequencies)?;
                    }

                    if !gains.is_empty() {
                        client.set_band_gains(&gains)?;
                    }
                }
            }

            Operation::ResetEqualizer => {
                client.reset_equalizer()?;
            }

            Operation::EqualizerResolution(resolution) => {
                client.set_resolution(resolution)?;
            }
        }

        let status = client.status()?;
        let presets = client.presets()?;

        let devices = match client.devices() {
            Ok(devices) => devices,
            Err(error) => {
                if device_error.is_none() {
                    device_error = Some(error.to_string());
                }
                DeviceList::default()
            }
        };

        Ok(Snapshot {
            status,
            presets,
            devices,
            device_error,
        })
    }
}
