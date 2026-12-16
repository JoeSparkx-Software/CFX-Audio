// SPDX-License-Identifier: AGPL-3.0-or-later

mod effects;

use crate::app::App;
use crate::message::Message;

use cosmic::iced::Length;
use cosmic::prelude::*;
use cosmic::widget;

pub fn main_view(app: &App) -> Element<'_, Message> {
    let mut content = widget::column::with_capacity(16)
        .spacing(16)
        .padding(24)
        .width(Length::Fill)
        .push(widget::text::title1("Cosmic Audio FX"))
        .push(widget::text::body(
            "System-wide audio enhancement for Linux",
        ));

    let connection_label = if app.busy {
        "Communicating with audio engine..."
    } else if app.error.is_some() {
        "Audio engine request failed"
    } else if app.status.is_some() {
        "Audio engine connected"
    } else {
        "Audio engine disconnected"
    };

    let mut refresh = widget::button::suggested("Refresh");

    if !app.busy {
        refresh = refresh.on_press(Message::Refresh);
    }

    content = content.push(
        widget::row::with_capacity(2)
            .spacing(12)
            .push(widget::text::body(connection_label))
            .push(refresh),
    );

    if let Some(error) = &app.error {
        content = content.push(widget::text::body(error.as_str()));
    }

    if let Some(status) = &app.status {
        let enabled = status.power;

        let mut power = widget::button::suggested(if enabled {
            "Disable enhancement"
        } else {
            "Enable enhancement"
        });

        if !app.busy {
            power = power.on_press(Message::SetPower(!enabled));
        }

        content = content
            .push(widget::text::title3("Audio enhancement"))
            .push(power);

        let preset = status.preset.as_deref().unwrap_or("Custom");

        let suffix = if status.modified { " (modified)" } else { "" };

        content = content.push(widget::text::title3(format!("Preset: {preset}{suffix}")));

        let mut preset_list = widget::column::with_capacity(app.presets.len()).spacing(6);

        for group in app.presets.chunks(3) {
            let mut row = widget::row::with_capacity(3).spacing(6);

            for preset in group {
                let mut button = widget::button::suggested(preset.name.as_str());

                if enabled && !app.busy {
                    button = button.on_press(Message::SelectPreset(preset.name.clone()));
                }

                row = row.push(button);
            }

            preset_list = preset_list.push(row);
        }

        content = content
            .push(preset_list)
            .push(widget::text::title3("Audio effects"))
            .push(effects::view(app));

        content = content.push(widget::text::body(format!(
            "Equalizer: {} bands",
            status.equalizer.num_bands,
        )));
    }

    widget::scrollable(content).into()
}
