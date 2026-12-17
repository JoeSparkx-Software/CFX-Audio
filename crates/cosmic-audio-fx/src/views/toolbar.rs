// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::app::App;
use crate::message::Message;

use cosmic::iced::Length;
use cosmic::prelude::*;
use cosmic::widget;

pub fn view(app: &App) -> Element<'_, Message> {
    let names: Vec<String> = app
        .presets
        .iter()
        .map(|preset| preset.name.clone())
        .collect();

    let selected = app
        .status
        .as_ref()
        .and_then(|status| status.preset.as_ref())
        .and_then(|name| names.iter().position(|item| item == name));

    let preset_control: Element<'_, Message> = if names.is_empty() {
        widget::text::body(
            selected
                .and_then(|index| names.get(index))
                .cloned()
                .unwrap_or_else(|| "Unavailable".into()),
        )
        .into()
    } else {
        let options = names.clone();

        widget::dropdown(names, selected, move |index| {
            Message::SelectPreset(options[index].clone())
        })
        .width(Length::Fill)
        .into()
    };

    let preset_column = widget::column::with_capacity(2)
        .spacing(6)
        .width(Length::Fill)
        .push(widget::text::body("Preset"))
        .push(preset_control);

    let output_column = widget::column::with_capacity(2)
        .spacing(6)
        .width(Length::Fill)
        .push(widget::text::body("Output device"))
        .push(widget::text::body("Device selection not yet available"));

    let enabled = app.status.as_ref().is_some_and(|status| status.power);

    let power_label = if enabled {
        "Disable audio enhancement"
    } else {
        "Enable audio enhancement"
    };

    let power = widget::button::icon(widget::icon::from_name("system-shutdown-symbolic"))
        .icon_size(24)
        .selected(enabled)
        .name(power_label)
        .tooltip(power_label)
        .on_press_maybe(app.status.as_ref().map(|_| Message::TogglePower));

    let settings = widget::button::icon(widget::icon::from_name("open-menu-symbolic"))
        .icon_size(24)
        .name("Settings")
        .tooltip("Settings")
        .on_press(Message::OpenSettings);

    widget::row::with_capacity(4)
        .spacing(12)
        .align_y(cosmic::iced::Alignment::Center)
        .width(Length::Fill)
        .push(preset_column)
        .push(output_column)
        .push(power)
        .push(settings)
        .into()
}
