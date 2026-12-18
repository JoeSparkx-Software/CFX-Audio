// SPDX-License-Identifier: AGPL-3.0-or-later

mod presets;

use crate::app::App;
use crate::appearance::Motion;
use crate::message::{EngineAction, Message, SettingsPage};
use crate::updates::{INSTALLED_VERSION, UpdateChannel};

use cosmic::iced::{Alignment, Length};
use cosmic::prelude::*;
use cosmic::widget;

pub fn view(app: &App) -> Element<'_, Message> {
    let mut navigation = widget::column::with_capacity(8)
        .spacing(8)
        .padding(12)
        .width(Length::Fixed(165.0));

    for page in SettingsPage::ALL {
        let item: Element<'_, Message> = if app.settings_page == page {
            widget::button::suggested(page.label())
                .width(Length::Fill)
                .on_press(Message::SettingsPageSelected(page))
                .into()
        } else {
            widget::button::standard(page.label())
                .width(Length::Fill)
                .on_press(Message::SettingsPageSelected(page))
                .into()
        };

        navigation = navigation.push(item);
    }

    let close = widget::button::icon(widget::icon::from_name("window-close-symbolic"))
        .icon_size(24)
        .name("Close settings")
        .tooltip("Return to audio controls")
        .on_press(Message::CloseSettings);

    let heading = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(12)
        .push(widget::text::title2(app.settings_page.label()).width(Length::Fill))
        .push(close);

    let mut content = widget::column::with_capacity(8)
        .spacing(16)
        .padding(16)
        .width(Length::Fill)
        .push(heading);

    content = match app.settings_page {
        SettingsPage::General => {
            let engine_status = match app.engine_action {
                Some(EngineAction::Restart) => "Restarting...",
                Some(EngineAction::Quit) => "Stopping...",
                None if app.starting_engine => "Starting...",
                None if app.status.is_some() => "Running",
                None => "Disconnected",
            };

            content = content
                .push(widget::text::title3("Startup"))
                .push(widget::text::body(
                    "Start audio processing automatically when you log in.",
                ));

            let startup_control: Element<'_, Message> = match app.login_enabled {
                Some(enabled) => {
                    widget::button::standard(if enabled { "Enabled" } else { "Disabled" })
                        .on_press_maybe(
                            (!app.login_busy).then_some(Message::SetLoginPreference(!enabled)),
                        )
                        .into()
                }

                None if app.login_busy => widget::text::body("Checking...").into(),

                None => widget::button::standard("Retry")
                    .on_press(Message::LoadLoginPreference)
                    .into(),
            };

            content = content.push(
                widget::row::with_capacity(2)
                    .align_y(Alignment::Center)
                    .spacing(12)
                    .push(widget::text::body("Start at login").width(Length::Fill))
                    .push(startup_control),
            );

            if let Some(error) = &app.login_error {
                content = content.push(widget::text::body(error.as_str()));
            }

            if let Some(error) = &app.engine_action_error {
                content = content.push(widget::text::body(error.as_str()));
            }

            let controls_available = app.engine_action.is_none() && !app.starting_engine;

            content
                .push(widget::text::title3("Background audio engine"))
                .push(
                    widget::row::with_capacity(2)
                        .align_y(Alignment::Center)
                        .spacing(12)
                        .push(widget::text::body("Engine status").width(Length::Fill))
                        .push(widget::text::body(engine_status)),
                )
                .push(widget::text::body(
                    "Audio processing continues when the application window closes.",
                ))
                .push(
                    widget::button::standard("Restart audio engine").on_press_maybe(
                        controls_available
                            .then_some(Message::EngineActionRequested(EngineAction::Restart)),
                    ),
                )
                .push(
                    widget::button::standard("Quit Cosmic Audio FX").on_press_maybe(
                        controls_available
                            .then_some(Message::EngineActionRequested(EngineAction::Quit)),
                    ),
                )
        }

        SettingsPage::Audio => {
            content = content
                .push(widget::text::title3("Automatic routing"))
                .push(widget::text::body(
                    "Use Cosmic Audio FX as the system output when the engine starts.",
                ));

            let routing_control: Element<'_, Message> = if let Some(status) = &app.status {
                widget::button::standard(if status.auto_route {
                    "Enabled"
                } else {
                    "Disabled"
                })
                .on_press_maybe(
                    (!app.busy && app.engine_action.is_none())
                        .then_some(Message::SetAutoRoute(!status.auto_route)),
                )
                .into()
            } else {
                widget::text::body("Unavailable").into()
            };

            content = content
                .push(
                    widget::row::with_capacity(2)
                        .align_y(Alignment::Center)
                        .spacing(12)
                        .push(widget::text::body("Automatic routing").width(Length::Fill))
                        .push(routing_control),
                )
                .push(widget::text::body(
                    "Changes take effect when the audio engine restarts.",
                ));

            let system_output = match app.devices.system_output.as_deref() {
                Some("cosmic_audio_fx") => "Cosmic Audio FX",
                Some(id) => app
                    .devices
                    .devices
                    .iter()
                    .find(|device| device.id == id)
                    .map(|device| device.name.as_str())
                    .unwrap_or(id),
                None => "Unavailable",
            };

            let physical_output = app
                .devices
                .selected
                .as_deref()
                .and_then(|id| app.devices.devices.iter().find(|device| device.id == id))
                .map(|device| device.name.as_str())
                .unwrap_or("Unavailable");

            content = content
                .push(widget::text::title3("Output devices"))
                .push(widget::text::body(format!(
                    "System output: {system_output}"
                )))
                .push(widget::text::body(format!(
                    "Playback device: {physical_output}"
                )))
                .push(
                    widget::button::standard("Restart audio engine").on_press_maybe(
                        (app.status.is_some()
                            && app.engine_action.is_none()
                            && !app.starting_engine)
                            .then_some(Message::EngineActionRequested(EngineAction::Restart)),
                    ),
                );

            if let Some(error) = &app.error {
                content = content.push(widget::text::body(error.as_str()));
            }

            if let Some(error) = &app.engine_action_error {
                content = content.push(widget::text::body(error.as_str()));
            }

            content
        }

        SettingsPage::Presets => content.push(presets::view(app)),

        SettingsPage::Equalizer => {
            if let Some(status) = &app.status {
                let eq = &status.equalizer;

                content
                    .push(widget::text::body(format!(
                        "Band resolution: {}",
                        eq.num_bands
                    )))
                    .push(widget::text::body(format!("Balance: {:+.0}", eq.balance)))
                    .push(widget::text::body(format!(
                        "Master gain: {:+.0} dB",
                        eq.master_gain
                    )))
                    .push(widget::text::body(format!("Filter Q: {:.1}", eq.filter_q)))
                    .push(widget::text::body(format!(
                        "Volume leveling: {:.1}",
                        eq.volume_leveling
                    )))
            } else {
                content.push(widget::text::body("Audio engine disconnected"))
            }
        }

        SettingsPage::Appearance => {
            let available = !app.appearance_busy && !app.appearance_locked;

            content = content
                .push(widget::text::title3("Application theme"))
                .push(widget::text::body(
                    "Cosmic Audio FX — independent desktop styling",
                ))
                .push(widget::text::title3("Spectrum visualizer"))
                .push(
                    widget::row::with_capacity(2)
                        .align_y(Alignment::Center)
                        .spacing(12)
                        .push(widget::text::body("Show visualizer").width(Length::Fill))
                        .push(
                            widget::button::standard(if app.appearance.visualizer {
                                "Enabled"
                            } else {
                                "Disabled"
                            })
                            .on_press_maybe(
                                available
                                    .then_some(Message::SetVisualizer(!app.appearance.visualizer)),
                            ),
                        ),
                )
                .push(widget::text::title3("Animation mode"));

            let mut modes = widget::row::with_capacity(3).spacing(8);

            for mode in Motion::ALL {
                let action = available.then_some(Message::SetMotion(mode));

                let item: Element<'_, Message> = if app.appearance.motion == mode {
                    widget::button::suggested(mode.label())
                        .on_press_maybe(action)
                        .into()
                } else {
                    widget::button::standard(mode.label())
                        .on_press_maybe(action)
                        .into()
                };

                modes = modes.push(item);
            }

            let description = match app.appearance.motion {
                Motion::Smooth => "Approximately 60 FPS.",
                Motion::Balanced => "Approximately 30 FPS.",
                Motion::Reduced => "Approximately 15 FPS without glow, reflections or peaks.",
            };

            content = content
                .push(modes)
                .push(widget::text::body(description))
                .push(
                    widget::button::standard("Restore defaults")
                        .on_press_maybe(available.then_some(Message::ResetAppearance)),
                );

            if app.appearance_busy {
                content = content.push(widget::text::body("Saving preferences..."));
            }

            if let Some(error) = &app.appearance_error {
                content = content.push(widget::text::body(error.as_str()));
            }

            if app.appearance_locked {
                content = content.push(widget::text::body(
                    "Appearance preferences could not be loaded.                      Back up the configuration file and restart the application.",
                ));
            }

            content
        }

        SettingsPage::Updates => {
            content = content
                .push(widget::text::title3("Software updates"))
                .push(widget::text::body(format!(
                    "Installed version: {INSTALLED_VERSION}"
                )))
                .push(widget::text::title3("Release channel"));

            let mut channels = widget::row::with_capacity(2).spacing(8);

            for (channel, label) in [
                (UpdateChannel::Stable, "Stable"),
                (UpdateChannel::Preview, "Preview"),
            ] {
                let action = (!app.update_busy
                    && !app.update_preferences_busy
                    && !app.update_preferences_locked)
                    .then_some(Message::SetUpdateChannel(channel));

                let button: Element<'_, Message> = if app.update_preferences.channel == channel {
                    widget::button::suggested(label)
                        .on_press_maybe(action)
                        .into()
                } else {
                    widget::button::standard(label)
                        .on_press_maybe(action)
                        .into()
                };

                channels = channels.push(button);
            }

            content = content
                .push(channels)
                .push(widget::text::body(match app.update_preferences.channel {
                    UpdateChannel::Stable => "Production releases only.",
                    UpdateChannel::Preview => "Includes alpha, beta and release candidates.",
                }))
                .push(
                    widget::row::with_capacity(2)
                        .align_y(Alignment::Center)
                        .spacing(12)
                        .push(widget::text::body("Check at startup").width(Length::Fill))
                        .push(
                            widget::button::standard(if app.update_preferences.automatic {
                                "Enabled"
                            } else {
                                "Disabled"
                            })
                            .on_press_maybe(
                                (!app.update_busy
                                    && !app.update_preferences_busy
                                    && !app.update_preferences_locked)
                                    .then_some(Message::SetAutomaticUpdates(
                                        !app.update_preferences.automatic,
                                    )),
                            ),
                        ),
                )
                .push(widget::text::body(
                    "Automatic checks occur at most once every 24 hours.",
                ))
                .push(
                    widget::button::suggested(if app.update_busy {
                        "Checking..."
                    } else {
                        "Check for updates"
                    })
                    .on_press_maybe(
                        (!app.update_busy && !app.update_preferences_busy)
                            .then_some(Message::CheckUpdates),
                    ),
                );

            if let Some(report) = &app.update_report {
                if let Some(release) = &report.latest {
                    let description = if report.available {
                        format!("Update available: {}", release.version)
                    } else {
                        "No newer release available".into()
                    };

                    content =
                        content
                            .push(widget::text::title3(description))
                            .push(widget::text::body(format!(
                                "Latest {}release: {}",
                                if release.prerelease { "preview " } else { "" },
                                release.version,
                            )));
                } else {
                    content = content.push(widget::text::body(
                        "No compatible published releases found for this channel.",
                    ));
                }
            }

            if let Some(error) = &app.update_preferences_error {
                content = content.push(widget::text::body(error.as_str()));
            }

            if app.update_preferences_locked {
                content = content.push(widget::text::body(
                    "Saved update preferences could not be loaded.                      Automatic checking is disabled.",
                ));
            }

            if let Some(error) = &app.update_error {
                content = content.push(widget::text::body(error.as_str()));
            }

            content.push(
                widget::button::standard("View release notes and downloads")
                    .on_press(Message::OpenReleasePage),
            )
        }

        SettingsPage::Support => content
            .push(widget::text::title3("Support development"))
            .push(widget::text::body(
                "Cosmic Audio FX is free and open-source.",
            ))
            .push(widget::text::body(
                "Optional donations help support continued development.",
            )),

        SettingsPage::About => content
            .push(widget::text::title1("Cosmic Audio FX"))
            .push(widget::text::body(concat!(
                "Version ",
                env!("CARGO_PKG_VERSION")
            )))
            .push(widget::text::body("Developed by JoeSparkx Software"))
            .push(widget::text::body(
                "Powered by the open-source FxSound DSP engine.",
            ))
            .push(widget::text::body("Licensed under AGPL-3.0-or-later.")),
    };

    widget::row::with_capacity(2)
        .spacing(12)
        .padding(8)
        .width(Length::Fill)
        .height(Length::Fill)
        .push(navigation)
        .push(widget::scrollable(content).width(Length::Fill))
        .into()
}
