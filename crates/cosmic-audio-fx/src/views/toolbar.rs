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

    let preset_control: Element<'_, Message> =
        if app.busy || app.status.as_ref().is_none_or(|s| !s.power) || names.is_empty() {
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

    widget::row::with_capacity(2)
        .spacing(24)
        .width(Length::Fill)
        .push(preset_column)
        .push(output_column)
        .into()
}
