// SPDX-License-Identifier: AGPL-3.0-or-later

mod applets;
mod presets;

use crate::app::App;
use crate::appearance::Motion;
use crate::links::ProjectLink;
use crate::message::{EngineAction, Message, SettingsPage};
use crate::renderer::RendererMode;
use crate::theme;
use crate::updates::{INSTALLED_VERSION, UpdateChannel};

use cosmic::iced::{Alignment, Length};
use cosmic::prelude::*;
use cosmic::widget;

pub fn view(app: &App) -> Element<'_, Message> {
    let mut navigation = widget::column::with_capacity(9)
        .spacing(5)
        .padding(12)
        .width(Length::Fixed(165.0));

    for page in SettingsPage::ALL {
        let item: Element<'_, Message> = if app.settings_page == page {
            theme::suggested_button(page.label())
                .width(Length::Fixed(140.0))
                .on_press(Message::SettingsPageSelected(page))
                .into()
        } else {
            theme::standard_button(page.label())
                .width(Length::Fixed(140.0))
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
        .spacing(10)
        .padding([0, 12])
        .width(Length::Fill);

    content = match app.settings_page {
        SettingsPage::General => {
            let themes = theme::ColorTheme::ALL;

            let labels: Vec<&str> = themes.iter().map(|palette| palette.label()).collect();

            let selected = themes
                .iter()
                .position(|palette| *palette == app.appearance.color_theme);

            content = content.push(widget::text::title3("Colour theme").size(18));

            if app.appearance_busy || app.appearance_locked {
                content = content.push(widget::text::body(app.appearance.color_theme.label()));
            } else {
                content = content.push(
                    theme::dropdown(labels, selected, move |index| {
                        Message::SetColorTheme(themes[index])
                    })
                    .width(Length::Fill),
                );
            }

            if let Some(error) = &app.appearance_error {
                content = content.push(widget::text::caption(error.as_str()));
            }

            content = content
                .push(widget::text::caption(
                    "Applies to the Control Centre and native COSMIC applet.",
                ))
                .push(widget::divider::horizontal::default());

            let engine_status = match app.engine_action {
                Some(EngineAction::Restart) => "Restarting...",
                Some(EngineAction::Quit) => "Stopping...",
                None if app.starting_engine => "Starting...",
                None if app.status.is_some() => "Running",
                None => "Disconnected",
            };

            content =
                content
                    .push(widget::text::title3("Startup").size(18))
                    .push(widget::text::body(
                        "Start audio processing automatically when you log in.",
                    ));

            let startup_control: Element<'_, Message> = match app.login_enabled {
                Some(enabled) => {
                    theme::standard_button(if enabled { "Enabled" } else { "Disabled" })
                        .on_press_maybe(
                            (!app.login_busy).then_some(Message::SetLoginPreference(!enabled)),
                        )
                        .into()
                }

                None if app.login_busy => widget::text::body("Checking...").into(),

                None => theme::standard_button("Retry")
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
                .push(widget::divider::horizontal::default())
                .push(widget::text::title3("Background audio engine").size(18))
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
                    theme::standard_button("Restart audio engine").on_press_maybe(
                        controls_available
                            .then_some(Message::EngineActionRequested(EngineAction::Restart)),
                    ),
                )
                .push(
                    theme::standard_button("Quit CFX Audio").on_press_maybe(
                        controls_available
                            .then_some(Message::EngineActionRequested(EngineAction::Quit)),
                    ),
                )
        }

        SettingsPage::Audio => {
            content = content
                .push(widget::text::title3("Automatic routing").size(18))
                .push(widget::text::body(
                    "Use CFX Audio as the system output when the engine starts.",
                ));

            let routing_control: Element<'_, Message> = if let Some(status) = &app.status {
                theme::standard_button(if status.auto_route {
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
                Some("cfx_audio") => "CFX Audio",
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
                .push(widget::divider::horizontal::default())
                .push(widget::text::title3("Output devices").size(18))
                .push(widget::text::body(format!(
                    "System output: {system_output}"
                )))
                .push(widget::text::body(format!(
                    "Playback device: {physical_output}"
                )))
                .push(
                    theme::standard_button("Restart audio engine").on_press_maybe(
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
                .push(widget::text::title3("Application theme").size(18))
                .push(widget::text::body(
                    "Change the application colour theme in General settings.",
                ))
                .push(widget::text::title3("Spectrum visualizer").size(18))
                .push(
                    widget::row::with_capacity(2)
                        .align_y(Alignment::Center)
                        .spacing(12)
                        .push(widget::text::body("Show visualizer").width(Length::Fill))
                        .push(
                            theme::standard_button(if app.appearance.visualizer {
                                "Enabled"
                            } else {
                                "Disabled"
                            })
                            .on_press_maybe(
                                available
                                    .then_some(Message::SetVisualizer(!app.appearance.visualizer)),
                            ),
                        ),
                );

            let renderer_names = RendererMode::ALL
                .iter()
                .map(|mode| mode.label())
                .collect::<Vec<_>>();

            let renderer_selection = RendererMode::ALL
                .iter()
                .position(|mode| *mode == app.appearance.renderer);

            content = content
                .push(widget::divider::horizontal::default())
                .push(widget::text::title3("Graphics renderer").size(18));

            if available {
                content = content.push(
                    crate::theme::dropdown(renderer_names, renderer_selection, |index| {
                        Message::SetRenderer(RendererMode::ALL[index])
                    })
                    .width(Length::Fill),
                );
            } else {
                content = content.push(widget::text::body(app.appearance.renderer.label()));
            }

            content = content
                .push(widget::text::caption(
                    "Automatic uses software OpenGL on X11. Changes take effect when the GUI is restarted.",
                ))
                .push(widget::divider::horizontal::default())
                .push(widget::text::title3("Animation mode").size(18));

            let mut modes = widget::row::with_capacity(3).spacing(8);

            for mode in Motion::ALL {
                let action = available.then_some(Message::SetMotion(mode));

                let item: Element<'_, Message> = if app.appearance.motion == mode {
                    theme::suggested_button(mode.label())
                        .on_press_maybe(action)
                        .into()
                } else {
                    theme::standard_button(mode.label())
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
                    theme::standard_button("Restore defaults")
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
                    "Appearance preferences could not be loaded. Back up the configuration file and restart the application.",
                ));
            }

            content
        }

        SettingsPage::Applets => content.push(applets::view(app)),

        SettingsPage::Updates => {
            content = content
                .push(widget::text::title3("Software updates").size(18))
                .push(widget::text::body(format!(
                    "Installed version: {INSTALLED_VERSION}"
                )))
                .push(widget::divider::horizontal::default())
                .push(widget::text::title3("Release channel").size(18));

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
                    theme::suggested_button(label).on_press_maybe(action).into()
                } else {
                    theme::standard_button(label).on_press_maybe(action).into()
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
                            theme::standard_button(if app.update_preferences.automatic {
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
                    theme::suggested_button(if app.update_busy {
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
                    "Saved update preferences could not be loaded. Automatic checking is disabled.",
                ));
            }

            if let Some(error) = &app.update_error {
                content = content.push(widget::text::body(error.as_str()));
            }

            content.push(
                theme::standard_button("View release notes and downloads")
                    .on_press(Message::OpenReleasePage),
            )
        }

        SettingsPage::Support => {
            let kofi_logo = widget::icon::from_svg_bytes(
                include_bytes!("../../../../../assets/branding/kofi/kofi_symbol.svg").as_slice(),
            );

            let available = !app.project_link_busy;

            let donation = widget::column::with_capacity(3)
                .spacing(12)
                .padding(16)
                .width(Length::Fill)
                .push(
                    widget::row::with_capacity(2)
                        .align_y(Alignment::Center)
                        .spacing(12)
                        .push(widget::icon(kofi_logo).size(44))
                        .push(widget::text::title3("Buy me a coffee").size(18)),
                )
                .push(widget::text::body(
                    "Optional donations support continued development, testing and maintenance of CFX Audio.",
                ))
                .push(
                    theme::suggested_button("Support me on Ko-fi")
                        .on_press_maybe(
                            available.then_some(
                                Message::OpenProjectLink(ProjectLink::KoFi),
                            ),
                        ),
                );

            content = content
                .push(widget::text::body(
                    "CFX Audio is free and open-source. All audio features are available without donations.",
                ))
                .push(
                    widget::container(donation)
                        .class(theme::panel_style())
                        .width(Length::Fill),
                )
                .push(widget::text::title3("Contribute").size(18))
                .push(widget::text::body(
                    "Bug reports, feedback and community contributions are welcome.",
                ))
                .push(
                    widget::row::with_capacity(2)
                        .spacing(8)
                        .push(
                            theme::standard_button("View project on GitHub")
                                .on_press_maybe(
                                    available.then_some(
                                        Message::OpenProjectLink(
                                            ProjectLink::Repository,
                                        ),
                                    ),
                                ),
                        )
                        .push(
                            theme::standard_button("Report a bug")
                                .on_press_maybe(
                                    available.then_some(
                                        Message::OpenProjectLink(
                                            ProjectLink::Issues,
                                        ),
                                    ),
                                ),
                        ),
                );

            if let Some(error) = &app.project_link_error {
                content = content.push(widget::text::body(error.as_str()));
            }

            content
        }

        SettingsPage::About => {
            let logo =
                widget::icon::from_svg_bytes(app.appearance.color_theme.logo_svg().into_bytes());

            let available = !app.project_link_busy;

            content = content
                .push(
                    widget::row::with_capacity(2)
                        .align_y(Alignment::Center)
                        .spacing(12)
                        .push(widget::icon(logo).size(56))
                        .push(
                            widget::column::with_capacity(2)
                                .spacing(4)
                                .push(widget::text::title1("CFX Audio Control Centre"))
                                .push(widget::text::body(concat!(
                                    "Version ",
                                    env!("CARGO_PKG_VERSION")
                                ))),
                        ),
                )
                .push(widget::text::body(
                    "Developed by JoeSparkx Software",
                ))
                .push(widget::text::body(
                    "System-wide audio enhancement for Linux, built with Rust, libcosmic and PipeWire.",
                ))
                .push(widget::text::title3("Acknowledgements").size(18))
                .push(widget::text::body(
                    "Powered by the open-source FxSound DSP engine. With thanks to the FxSound project, its contributors and the wider open-source community.",
                ))
                .push(
                    theme::standard_button("FxSound project")
                        .on_press_maybe(
                            available.then_some(
                                Message::OpenProjectLink(ProjectLink::FxSound),
                            ),
                        ),
                )
                .push(widget::text::title3("Licence").size(18))
                .push(widget::text::body(
                    "GNU Affero General Public License — AGPL-3.0-or-later.",
                ))
                .push(
                    widget::row::with_capacity(2)
                        .spacing(8)
                        .push(
                            theme::standard_button("View licence")
                                .on_press_maybe(
                                    available.then_some(
                                        Message::OpenProjectLink(ProjectLink::License),
                                    ),
                                ),
                        )
                        .push(
                            theme::standard_button("Source code")
                                .on_press_maybe(
                                    available.then_some(
                                        Message::OpenProjectLink(ProjectLink::Repository),
                                    ),
                                ),
                        ),
                );

            if let Some(error) = &app.project_link_error {
                content = content.push(widget::text::body(error.as_str()));
            }

            content
        }
    };

    widget::row::with_capacity(2)
        .spacing(12)
        .padding(8)
        .width(Length::Fill)
        .height(Length::Fill)
        .push(navigation)
        .push(
            widget::column::with_capacity(2)
                .spacing(12)
                .padding([12, 16])
                .width(Length::Fill)
                .height(Length::Fill)
                .push(heading)
                .push(
                    widget::scrollable(content)
                        .width(Length::Fill)
                        .height(Length::Fill),
                ),
        )
        .into()
}
