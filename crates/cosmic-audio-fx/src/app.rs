// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::message::{Message, SettingsPage, Snapshot};
use crate::views;

use cosmic::app::Task;
use cosmic::prelude::*;
use cosmic::{Core, executor, iced};

use cosmic_audio_core::{AudioClient, AudioError, AudioStatus, Effect, Preset};

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

const UPDATE_INTERVAL: Duration = Duration::from_millis(33);
const REFRESH_INTERVAL: Duration = Duration::from_secs(1);

#[derive(Debug, Clone)]
enum Operation {
    Refresh,
    Power(bool),
    Preset(String),
    Effects(Vec<(Effect, f32)>),
    EqualizerGains(usize, Vec<(usize, f32)>),
}

pub struct App {
    core: Core,

    pub status: Option<AudioStatus>,
    pub presets: Vec<Preset>,
    pub effect_values: [f32; 5],

    pub busy: bool,
    pub error: Option<String>,

    pub settings_open: bool,
    pub settings_page: SettingsPage,

    pending_power: Option<bool>,
    pending_effects: [Option<f32>; 5],
    pending_eq_gains: BTreeMap<usize, f32>,
    last_refresh: Instant,
}

impl cosmic::Application for App {
    type Executor = executor::Default;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = "io.github.JoeSparkx_Software.CosmicAudioFX";

    fn header_start(&self) -> Vec<Element<'_, Message>> {
        let logo = cosmic::widget::icon::from_svg_bytes(
            include_bytes!("../../../assets/icons/cosmic-audio-fx.svg").as_slice(),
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
        let mut app = Self {
            core,
            status: None,
            presets: Vec::new(),
            effect_values: [0.0; 5],
            busy: false,
            error: None,
            settings_open: false,
            settings_page: SettingsPage::General,
            pending_power: None,
            pending_effects: [None; 5],
            pending_eq_gains: BTreeMap::new(),
            last_refresh: Instant::now(),
        };

        app.set_header_title("Cosmic Audio FX".into());

        let title_task = if let Some(id) = app.core.main_window_id() {
            app.set_window_title("Cosmic Audio FX".into(), id)
        } else {
            Task::none()
        };

        let load_task = app.execute(Operation::Refresh);

        (app, Task::batch([title_task, load_task]))
    }

    fn subscription(&self) -> iced::Subscription<Message> {
        if !self.busy
            && (self.pending_power.is_some()
                || self.pending_effects.iter().any(Option::is_some)
                || !self.pending_eq_gains.is_empty())
        {
            iced::time::every(UPDATE_INTERVAL).map(|_| Message::Tick)
        } else {
            iced::time::every(REFRESH_INTERVAL).map(|_| Message::Tick)
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Loaded(result) => {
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
                        }

                        // Preserve newer edits over older IPC responses.
                        for band in &mut snapshot.status.equalizer.bands {
                            if let Some(gain) = self.pending_eq_gains.get(&band.index) {
                                band.gain = *gain;
                            }
                        }

                        for (index, effect) in Effect::ALL.iter().enumerate() {
                            self.effect_values[index] = self.pending_effects[index]
                                .unwrap_or_else(|| snapshot.status.effects.get(*effect));
                        }

                        if !snapshot.status.power {
                            self.pending_effects = [None; 5];
                            self.pending_eq_gains.clear();
                        }

                        self.status = Some(snapshot.status);
                        self.presets = snapshot.presets;
                        self.error = None;
                    }

                    Err(error) => {
                        self.error = Some(error);
                        self.status = None;
                        self.presets.clear();
                        self.pending_power = None;
                        self.pending_effects = [None; 5];
                        self.pending_eq_gains.clear();
                    }
                }

                Task::none()
            }

            Message::Tick => self.tick(),

            Message::OpenSettings => {
                self.settings_open = true;
                Task::none()
            }

            Message::CloseSettings => {
                self.settings_open = false;
                Task::none()
            }

            Message::SettingsPageSelected(page) => {
                self.settings_page = page;
                Task::none()
            }

            Message::TogglePower => {
                if let Some(status) = &self.status {
                    let current = self.pending_power.unwrap_or(status.power);

                    let desired = !current;

                    self.pending_effects = [None; 5];
                    self.pending_eq_gains.clear();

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

                self.execute(Operation::Preset(name))
            }

            Message::EqualizerRedraw => Task::none(),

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
                if let Some(status) = &mut self.status
                    && status.power
                {
                    for band in &mut status.equalizer.bands {
                        band.gain = 0.0;
                        self.pending_eq_gains.insert(band.index, 0.0);
                    }

                    status.modified = true;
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

    fn view(&self) -> Element<'_, Message> {
        views::main_view(self)
    }
}

impl App {
    fn tick(&mut self) -> Task<Message> {
        if self.busy {
            return Task::none();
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

        if !self.pending_eq_gains.is_empty()
            && let Some(status) = &self.status
            && status.power
        {
            let count = status.equalizer.num_bands;

            let changes = std::mem::take(&mut self.pending_eq_gains)
                .into_iter()
                .collect();

            return self.execute(Operation::EqualizerGains(count, changes));
        }

        if self.last_refresh.elapsed() >= REFRESH_INTERVAL {
            return self.execute(Operation::Refresh);
        }

        Task::none()
    }

    fn execute(&mut self, operation: Operation) -> Task<Message> {
        self.busy = true;

        cosmic::iced::Task::perform(
            async move {
                tokio::task::spawn_blocking(move || Self::perform(operation))
                    .await
                    .map_err(|error| error.to_string())
                    .and_then(|result| result.map_err(|error| error.to_string()))
            },
            |result| cosmic::Action::App(Message::Loaded(result)),
        )
    }

    fn perform(operation: Operation) -> Result<Snapshot, AudioError> {
        let client = AudioClient::new()?;

        match operation {
            Operation::Refresh => {}

            Operation::Power(enabled) => {
                client.set_power(enabled)?;
            }

            Operation::Preset(name) => {
                client.set_preset(&name)?;
            }

            Operation::Effects(changes) => {
                client.set_effects(&changes)?;
            }

            Operation::EqualizerGains(count, changes) => {
                // Avoid applying stale indices after an external
                // change in equalizer resolution.
                let current = client.status()?;

                if current.power && current.equalizer.num_bands == count {
                    client.set_band_gains(&changes)?;
                }
            }
        }

        Ok(Snapshot {
            status: client.status()?,
            presets: client.presets()?,
        })
    }
}
