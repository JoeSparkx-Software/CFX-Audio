// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::app::App;
use crate::message::Message;
use crate::theme;

use cosmic::iced::{Alignment, Length};
use cosmic::prelude::*;
use cosmic::widget;

pub fn view(app: &App) -> Element<'_, Message> {
    let mut content = widget::column::with_capacity(12)
        .spacing(12)
        .width(Length::Fill);

    if let Some(state) = &app.applets {
        content = content
            .push(widget::text::title3("Desktop integration").size(18))
            .push(widget::text::body(format!(
                "Desktop: {} ({})",
                state.desktop, state.session
            )));

        let labels: Vec<String> = state
            .providers
            .iter()
            .map(|provider| provider.name.clone())
            .collect();

        let ids: Vec<String> = state
            .providers
            .iter()
            .map(|provider| provider.id.clone())
            .collect();

        let selection = ids
            .iter()
            .position(|id| app.applet_provider.as_ref() == Some(id));

        let provider = selection.and_then(|index| state.providers.get(index));

        content = content.push(widget::text::body("Applet provider"));

        if !labels.is_empty() {
            content = content.push(
                theme::dropdown(labels, selection, move |index| {
                    Message::AppletProviderSelected(ids[index].clone())
                })
                .width(Length::Fill),
            );
        } else {
            content = content.push(widget::text::body("No applet providers detected."));
        }

        if state.portable {
            content = content.push(widget::text::body(
                "Applet integration requires a native package.",
            ));
        } else if provider.is_none() {
            content = content.push(widget::text::caption(
                "Install a compatible CFX Audio applet to continue.",
            ));
        } else if let Some(provider) = provider.filter(|provider| !provider.is_native_cosmic()) {
            content = content
                .push(widget::text::body("Provider registration: Detected"))
                .push(widget::text::body(
                    if provider.compatible(&state.desktop, &state.session) {
                        "Desktop compatibility: Compatible"
                    } else {
                        "Desktop compatibility: Incompatible"
                    },
                ))
                .push(widget::text::caption(
                    "This community provider requires its own desktop management backend.",
                ));
        } else if !state.compatible {
            content = content.push(widget::text::body(
                "The selected applet is incompatible with this desktop.",
            ));
        } else {
            let registered = !state.registered.is_empty();

            content = content.push(widget::text::body(if state.installed {
                "Installation: Installed"
            } else {
                "Installation: Not found"
            }));

            if !state.panels.is_empty() {
                let names = state.panels.clone();
                let selection = names
                    .iter()
                    .position(|name| app.applet_panel.as_ref() == Some(name));

                let choices = names.clone();

                content = content
                    .push(widget::divider::horizontal::default())
                    .push(widget::text::title3("Panel placement").size(18))
                    .push(
                        crate::theme::dropdown(names, selection, move |index| {
                            Message::AppletPanelSelected(choices[index].clone())
                        })
                        .width(Length::Fill),
                    );
            }

            content = content
                .push(widget::text::body(if registered {
                    format!("Registered on: {}", state.registered.join(", "))
                } else {
                    "Not registered".into()
                }))
                .push(widget::text::body(if registered {
                    "Automatic activation: Enabled"
                } else {
                    "Automatic activation: Disabled"
                }))
                .push(widget::divider::horizontal::default())
                .push(widget::text::title3("Applet management").size(18))
                .push(
                    widget::row::with_capacity(2)
                        .spacing(8)
                        .align_y(Alignment::Center)
                        .push(
                            theme::suggested_button("Start applet").on_press_maybe(
                                (!app.applets_busy
                                    && state.installed
                                    && !registered
                                    && app.applet_panel.is_some())
                                .then_some(Message::StartApplet),
                            ),
                        )
                        .push(theme::standard_button("Stop applet").on_press_maybe(
                            (!app.applets_busy && registered).then_some(Message::StopApplet),
                        )),
                );
        }
    }

    if app.applets_busy {
        content = content.push(widget::text::body("Updating desktop integration..."));
    }

    if let Some(error) = &app.applets_error {
        content = content.push(widget::text::body(error.as_str()));
    }

    content
        .push(
            theme::standard_button("Refresh status")
                .on_press_maybe((!app.applets_busy).then_some(Message::RefreshApplets)),
        )
        .push(widget::text::caption(
            "Stopping an applet does not stop audio processing.",
        ))
        .into()
}
