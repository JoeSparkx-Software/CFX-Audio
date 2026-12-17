// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::message::{Message, SettingsPage, Snapshot};
use crate::views;

use cosmic::app::Task;
use cosmic::prelude::*;
use cosmic::{Core, executor, iced};

use cosmic_audio_core::{AudioClient, AudioError, AudioStatus, Effect, Preset};

use std::time::{Duration, Instant};

const UPDATE_INTERVAL: Duration = Duration::from_millis(33);
const REFRESH_INTERVAL: Duration = Duration::from_secs(1);

#[derive(Debug, Clone)]
enum Operation {
    Refresh,
    Power(bool),
    Preset(String),
    Effects(Vec<(Effect, f32)>),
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
            && (self.pending_power.is_some() || self.pending_effects.iter().any(Option::is_some))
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
                    Ok(snapshot) => {
                        for (index, effect) in Effect::ALL.iter().enumerate() {
                            self.effect_values[index] = self.pending_effects[index]
                                .unwrap_or_else(|| snapshot.status.effects.get(*effect));
                        }

                        if !snapshot.status.power {
                            self.pending_effects = [None; 5];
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

                self.execute(Operation::Preset(name))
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
        }

        Ok(Snapshot {
            status: client.status()?,
            presets: client.presets()?,
        })
    }
}
