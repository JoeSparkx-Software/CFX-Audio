// SPDX-License-Identifier: AGPL-3.0-or-later

use std::time::Duration;

use cosmic::applet::token::subscription::{
    TokenRequest, TokenUpdate, activation_token_subscription,
};
use cosmic::cctk::sctk::reexports::calloop;

use cfx_applet_core::{AppletAction, AppletController, AppletSnapshot, SystemVolume, VolumeState};

use cosmic::{
    Core, Element,
    app::Task,
    executor,
    iced::{self, Alignment, Length, window},
    surface, widget,
};

const APP_ID: &str = "io.github.JoeSparkx_Software.CFXAudio.Applet";
const ICON_NAME: &str = "cfx-audio-symbolic";

fn main() -> iced::Result {
    cosmic::applet::run::<Applet>(())
}

struct Applet {
    color_theme: cfx_ui_theme::ColorTheme,
    about_open: bool,
    launch_error: Option<String>,
    token_tx: Option<calloop::channel::Sender<TokenRequest>>,

    core: Core,
    popup: Option<window::Id>,

    snapshot: Option<AppletSnapshot>,
    engine_busy: bool,
    engine_error: Option<String>,
    pending_action: Option<AppletAction>,

    volume: Option<VolumeState>,
    volume_busy: bool,
    volume_error: Option<String>,
    pending_volume: Option<u8>,
    pending_mute: Option<bool>,
}

#[derive(Debug, Clone)]
enum Message {
    OpenMain,
    OpenAbout,
    CloseAbout,
    Token(TokenUpdate),
    GuiLaunched(bool),

    TogglePopup,
    Closed(window::Id),
    Refresh,
    FlushVolume,
    EngineAction(AppletAction),
    EngineLoaded(Result<AppletSnapshot, String>),
    VolumeChanged(u8),
    MuteChanged(bool),
    VolumeLoaded(Result<VolumeState, String>),
}

impl Applet {
    fn launch_gui(token: Option<String>) -> Task<Message> {
        iced::Task::perform(
            async move {
                let mut command = std::process::Command::new("cfx-audio");

                command.env_remove("WAYLAND_SOCKET");
                command.env_remove("X_PRIVILEGED_WAYLAND_SOCKET");

                if let Some(token) = token {
                    command.env("XDG_ACTIVATION_TOKEN", &token);
                    command.env("DESKTOP_STARTUP_ID", &token);
                }

                cosmic_launch::process::spawn(command).await.is_some()
            },
            |success| cosmic::Action::App(Message::GuiLaunched(success)),
        )
    }

    fn refresh(&mut self) -> Task<Message> {
        if let Ok(palette) = cfx_ui_theme::palettes::load_saved_theme() {
            self.color_theme = palette;
        }

        let engine = self.run_engine(None);
        let volume = self.flush_volume(true);

        Task::batch([engine, volume])
    }

    fn run_engine(&mut self, action: Option<AppletAction>) -> Task<Message> {
        if self.engine_busy {
            if action.is_some() {
                self.pending_action = action;
            }

            return Task::none();
        }

        self.engine_busy = true;

        iced::Task::perform(
            async move {
                tokio::task::spawn_blocking(move || {
                    let controller = AppletController::new().map_err(|error| error.to_string())?;

                    if let Some(action) = action {
                        controller
                            .execute(action)
                            .map_err(|error| error.to_string())?;
                    }

                    controller.snapshot().map_err(|error| error.to_string())
                })
                .await
                .map_err(|error| error.to_string())
                .and_then(|result| result)
            },
            |result| cosmic::Action::App(Message::EngineLoaded(result)),
        )
    }

    fn flush_volume(&mut self, refresh: bool) -> Task<Message> {
        if self.volume_busy {
            return Task::none();
        }

        if !refresh && self.pending_volume.is_none() && self.pending_mute.is_none() {
            return Task::none();
        }

        let percent = self.pending_volume.take();
        let muted = self.pending_mute.take();

        self.volume_busy = true;

        iced::Task::perform(
            async move {
                tokio::task::spawn_blocking(move || {
                    if let Some(percent) = percent {
                        SystemVolume::set_percent(percent).map_err(|error| error.to_string())?;
                    }

                    if let Some(muted) = muted {
                        SystemVolume::set_muted(muted).map_err(|error| error.to_string())?;
                    }

                    SystemVolume::read().map_err(|error| error.to_string())
                })
                .await
                .map_err(|error| error.to_string())
                .and_then(|result| result)
            },
            |result| cosmic::Action::App(Message::VolumeLoaded(result)),
        )
    }
}

impl cosmic::Application for Applet {
    type Executor = executor::Default;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = APP_ID;

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, _flags: ()) -> (Self, Task<Message>) {
        (
            Self {
                color_theme: cfx_ui_theme::palettes::load_saved_theme().unwrap_or_default(),
                core,
                popup: None,
                about_open: false,
                launch_error: None,
                token_tx: None,
                snapshot: None,
                engine_busy: false,
                engine_error: None,
                pending_action: None,
                volume: None,
                volume_busy: false,
                volume_error: None,
                pending_volume: None,
                pending_mute: None,
            },
            Task::none(),
        )
    }

    fn subscription(&self) -> iced::Subscription<Message> {
        let mut subscriptions = vec![activation_token_subscription(APP_ID).map(Message::Token)];

        if self.popup.is_some() {
            subscriptions.push(iced::time::every(Duration::from_secs(1)).map(|_| Message::Refresh));
        }

        if self.pending_volume.is_some() || self.pending_mute.is_some() {
            subscriptions
                .push(iced::time::every(Duration::from_millis(120)).map(|_| Message::FlushVolume));
        }

        iced::Subscription::batch(subscriptions)
    }

    fn on_close_requested(&self, id: window::Id) -> Option<Message> {
        Some(Message::Closed(id))
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::OpenMain => {
                self.launch_error = None;

                if let Some(tx) = &self.token_tx
                    && tx
                        .send(TokenRequest {
                            app_id: APP_ID.to_string(),
                            exec: "cfx-audio".to_string(),
                        })
                        .is_ok()
                {
                    return Task::none();
                }

                Self::launch_gui(None)
            }

            Message::Token(update) => match update {
                TokenUpdate::Init(tx) => {
                    self.token_tx = Some(tx);
                    Task::none()
                }

                TokenUpdate::Finished => {
                    self.token_tx = None;
                    Task::none()
                }

                TokenUpdate::ActivationToken { token, .. } => Self::launch_gui(token),
            },

            Message::GuiLaunched(success) => {
                if success {
                    if let Some(id) = self.popup.take() {
                        return surface::surface_task(surface::action::destroy_popup(id));
                    }
                } else {
                    self.launch_error = Some("Unable to open CFX Audio".to_string());
                }

                Task::none()
            }

            Message::OpenAbout => {
                self.about_open = true;
                Task::none()
            }

            Message::CloseAbout => {
                self.about_open = false;
                Task::none()
            }

            Message::TogglePopup => {
                self.about_open = false;
                if let Some(id) = self.popup.take() {
                    surface::surface_task(surface::action::destroy_popup(id))
                } else if let Some(parent) = self.core.main_window_id() {
                    let popup_task = surface::surface_task(surface::action::app_popup(
                        |_| Default::default(),
                        move |app: &mut Applet| {
                            let id = window::Id::unique();
                            app.popup = Some(id);

                            app.core
                                .applet
                                .get_popup_settings(parent, id, None, None, None)
                        },
                        None,
                    ));

                    Task::batch([popup_task, self.refresh()])
                } else {
                    Task::none()
                }
            }

            Message::Closed(id) => {
                if self.popup == Some(id) {
                    self.popup = None;
                }

                Task::none()
            }

            Message::Refresh => self.refresh(),

            Message::FlushVolume => self.flush_volume(false),

            Message::EngineAction(action) => self.run_engine(Some(action)),

            Message::EngineLoaded(result) => {
                self.engine_busy = false;

                match result {
                    Ok(snapshot) => {
                        self.snapshot = Some(snapshot);
                        self.engine_error = None;
                    }

                    Err(error) => {
                        self.snapshot = None;
                        self.engine_error = Some(error);
                    }
                }

                if let Some(action) = self.pending_action.take() {
                    self.run_engine(Some(action))
                } else {
                    Task::none()
                }
            }

            Message::VolumeChanged(percent) => {
                self.pending_volume = Some(percent);
                Task::none()
            }

            Message::MuteChanged(muted) => {
                self.pending_mute = Some(muted);
                self.flush_volume(false)
            }

            Message::VolumeLoaded(result) => {
                self.volume_busy = false;

                match result {
                    Ok(volume) => {
                        self.volume = Some(volume);
                        self.volume_error = None;
                    }

                    Err(error) => {
                        self.volume = None;
                        self.volume_error = Some(error);
                    }
                }

                Task::none()
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        self.core
            .applet
            .autosize_window(
                self.core
                    .applet
                    .icon_button(ICON_NAME)
                    .on_press(Message::TogglePopup),
            )
            .into()
    }

    fn view_window(&self, id: window::Id) -> Element<'_, Message> {
        if self.popup != Some(id) {
            return widget::text::body("").into();
        }

        if self.about_open {
            let about = widget::column::with_capacity(8)
                .spacing(12)
                .padding(16)
                .width(Length::Fill)
                .align_x(Alignment::Center)
                .push(
                    widget::icon(widget::icon::from_svg_bytes(
                        self.color_theme.logo_svg().into_bytes(),
                    ))
                    .size(64),
                )
                .push(widget::text::title3("CFX Audio"))
                .push(widget::text::body(format!(
                    "Version {}",
                    env!("CARGO_PKG_VERSION")
                )))
                .push(widget::text::body("Native COSMIC Applet"))
                .push(widget::text::caption("JoeSparkx Software"))
                .push(widget::text::caption("AGPL-3.0-or-later"))
                .push(widget::button::standard("Back").on_press(Message::CloseAbout));

            return self.core.applet.popup_container(about).into();
        }

        let mut content = widget::column::with_capacity(12)
            .spacing(12)
            .padding(16)
            .width(Length::Fill);

        let status_label = match &self.snapshot {
            Some(snapshot) if snapshot.status.power => "Enhancement active",

            Some(_) => "Enhancement disabled",

            None if self.engine_busy => "Connecting...",

            None => "Engine unavailable",
        };

        let power_action = self
            .snapshot
            .as_ref()
            .map(|snapshot| Message::EngineAction(AppletAction::SetPower(!snapshot.status.power)));

        let enhancement_enabled = self
            .snapshot
            .as_ref()
            .is_some_and(|snapshot| snapshot.status.power);

        let power_button =
            widget::button::icon(widget::icon::from_name("system-shutdown-symbolic"))
                .icon_size(24)
                .on_press_maybe(power_action);

        content = content.push(
            widget::row::with_capacity(2)
                .spacing(12)
                .align_y(Alignment::Center)
                .push(
                    widget::column::with_capacity(2)
                        .width(Length::Fill)
                        .push(
                            widget::row::with_capacity(2)
                                .spacing(8)
                                .align_y(Alignment::Center)
                                .push(
                                    widget::icon(widget::icon::from_svg_bytes(
                                        self.color_theme.logo_svg().into_bytes(),
                                    ))
                                    .size(28),
                                )
                                .push(widget::text::title3("CFX Audio")),
                        )
                        .push(widget::text::caption(status_label)),
                )
                .push(
                    widget::container(power_button).class(cfx_ui_theme::power_style(
                        enhancement_enabled,
                        self.color_theme,
                    )),
                ),
        );

        content = content.push(widget::divider::horizontal::default());

        if let Some(volume) = self.volume {
            let percent = self.pending_volume.map(f32::from).unwrap_or(volume.percent);

            let muted = self.pending_mute.unwrap_or(volume.muted);

            let mute_icon = if muted || percent == 0.0 {
                "audio-volume-muted-symbolic"
            } else {
                "audio-volume-high-symbolic"
            };

            content = content
                .push(
                    widget::row::with_capacity(2)
                        .push(widget::text::body("Volume").width(Length::Fill))
                        .push(widget::text::body(format!("{percent:.0}%"))),
                )
                .push(
                    widget::row::with_capacity(2)
                        .spacing(10)
                        .align_y(Alignment::Center)
                        .push(
                            widget::button::icon(widget::icon::from_name(mute_icon))
                                .on_press(Message::MuteChanged(!muted)),
                        )
                        .push(
                            widget::slider(
                                0.0..=f32::from(SystemVolume::MAX_PERCENT),
                                percent.clamp(0.0, f32::from(SystemVolume::MAX_PERCENT)),
                                |value: f32| Message::VolumeChanged(value.round() as u8),
                            )
                            .step(1.0_f32)
                            .class(cfx_ui_theme::slider_style(self.color_theme))
                            .width(Length::Fill),
                        ),
                );
        } else {
            content = content.push(widget::text::caption("System volume unavailable"));
        }

        if let Some(error) = &self.volume_error {
            content = content.push(widget::text::caption(error.as_str()));
        }

        content = content.push(widget::divider::horizontal::default());

        if let Some(snapshot) = &self.snapshot {
            let devices = &snapshot.devices.devices;

            let device_names: Vec<String> =
                devices.iter().map(|device| device.name.clone()).collect();

            let device_ids: Vec<String> = devices.iter().map(|device| device.id.clone()).collect();

            let selected_device = snapshot
                .devices
                .selected
                .as_ref()
                .and_then(|id| device_ids.iter().position(|item| item == id));

            content = content.push(widget::text::body("Output device"));

            if device_names.is_empty() {
                content = content.push(widget::text::caption("No output devices available"));
            } else {
                content = content.push(
                    cfx_ui_theme::dropdown(device_names, selected_device, move |index| {
                        Message::EngineAction(AppletAction::SelectDevice(device_ids[index].clone()))
                    })
                    .width(Length::Fill),
                );
            }

            let presets: Vec<String> = snapshot
                .presets
                .iter()
                .map(|preset| preset.name.clone())
                .collect();

            let selected_preset = snapshot
                .status
                .preset
                .as_ref()
                .and_then(|name| presets.iter().position(|item| item == name));

            content = content.push(widget::text::body("Sound preset"));

            if presets.is_empty() {
                content = content.push(widget::text::caption("No presets available"));
            } else {
                let preset_names = presets.clone();

                content = content.push(
                    cfx_ui_theme::dropdown(presets, selected_preset, move |index| {
                        Message::EngineAction(AppletAction::SelectPreset(
                            preset_names[index].clone(),
                        ))
                    })
                    .width(Length::Fill),
                );
            }

            if snapshot.status.modified {
                content = content.push(widget::text::caption("Preset modified"));
            }
        }

        if let Some(error) = &self.engine_error {
            content = content.push(widget::text::caption(error.as_str()));
        }

        content = content
            .push(widget::divider::horizontal::default())
            .push(
                cosmic::applet::menu_button(
                    widget::row::with_capacity(2)
                        .spacing(12)
                        .align_y(Alignment::Center)
                        .push(
                            widget::icon(
                                widget::icon::from_name("preferences-system-symbolic").into(),
                            )
                            .size(20),
                        )
                        .push(widget::text::body("Open Control Centre")),
                )
                .on_press(Message::OpenMain),
            )
            .push(
                cosmic::applet::menu_button(
                    widget::row::with_capacity(2)
                        .spacing(12)
                        .align_y(Alignment::Center)
                        .push(
                            widget::icon(widget::icon::from_name("help-about-symbolic").into())
                                .size(20),
                        )
                        .push(widget::text::body("About")),
                )
                .on_press(Message::OpenAbout),
            );

        if let Some(error) = &self.launch_error {
            content = content.push(widget::text::caption(error.as_str()));
        }

        self.core.applet.popup_container(content).into()
    }

    fn style(&self) -> Option<iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}
