// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::message::{Message, Snapshot};
use crate::views;

use cosmic::app::Task;
use cosmic::prelude::*;
use cosmic::{Core, executor};

use cosmic_audio_core::{AudioClient, AudioError, AudioStatus, Effect, Preset};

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
    pub dirty: bool,
    pub error: Option<String>,
}

impl cosmic::Application for App {
    type Executor = executor::Default;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = "io.github.JoeSparkx_Software.CosmicAudioFX";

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
            dirty: false,
            error: None,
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

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Loaded(result) => {
                self.busy = false;

                match result {
                    Ok(snapshot) => {
                        for (index, effect) in Effect::ALL.iter().enumerate() {
                            self.effect_values[index] = snapshot.status.effects.get(*effect);
                        }

                        self.status = Some(snapshot.status);
                        self.presets = snapshot.presets;
                        self.error = None;
                        self.dirty = false;
                    }

                    Err(error) => {
                        self.error = Some(error);
                    }
                }

                Task::none()
            }

            Message::Refresh if !self.busy => self.execute(Operation::Refresh),

            Message::SetPower(enabled) if !self.busy => self.execute(Operation::Power(enabled)),

            Message::SelectPreset(name) if !self.busy => self.execute(Operation::Preset(name)),

            Message::EffectChanged(effect, value) if !self.busy => {
                if let Some(index) = Effect::ALL.iter().position(|item| *item == effect) {
                    self.effect_values[index] = value;
                    self.dirty = true;
                }

                Task::none()
            }

            Message::ApplyEffects if !self.busy && self.dirty => {
                let changes = Effect::ALL.into_iter().zip(self.effect_values).collect();

                self.execute(Operation::Effects(changes))
            }

            _ => Task::none(),
        }
    }

    fn view(&self) -> Element<'_, Message> {
        views::main_view(self)
    }
}

impl App {
    fn execute(&mut self, operation: Operation) -> Task<Message> {
        self.busy = true;
        self.error = None;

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
