// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::app::App;
use crate::message::Message;
use crate::theme;

use cosmic::iced::{Alignment, Length};
use cosmic::prelude::*;
use cosmic::widget;

pub fn view(app: &App) -> Element<'_, Message> {
    let names: Vec<String> = app
        .presets
        .iter()
        .map(|preset| preset.name.clone())
        .collect();

    let current = app
        .status
        .as_ref()
        .and_then(|status| status.preset.as_deref());

    let modified = app.status.as_ref().is_some_and(|status| status.modified);

    let mut labels = vec!["Unsaved".to_string()];

    labels.extend(names.iter().map(|name| {
        if modified && current == Some(name.as_str()) {
            format!("{name} *")
        } else {
            name.clone()
        }
    }));

    let selected = current
        .and_then(|name| names.iter().position(|item| item == name))
        .map(|index| index + 1)
        .unwrap_or(0);

    let preset_control: Element<'_, Message> = if names.is_empty() {
        widget::text::body("Unavailable").size(12).into()
    } else {
        widget::dropdown(labels, Some(selected), move |index| {
            index
                .checked_sub(1)
                .and_then(|index| names.get(index))
                .map(|name| Message::SelectPreset(name.clone()))
                .unwrap_or(Message::Tick)
        })
        .width(Length::Fill)
        .into()
    };

    let preset_column = widget::column::with_capacity(2)
        .spacing(3)
        .width(Length::Fill)
        .push(widget::text::body("Preset").size(12))
        .push(
            widget::container(preset_control)
                .width(Length::Fill)
                .height(Length::Fixed(32.0))
                .align_y(Alignment::Center)
                .padding([0, 8])
                .class(theme::control_style()),
        );

    let output_content: Element<'_, Message> = if app.devices.devices.is_empty() {
        widget::text::body("Output unavailable")
            .size(12)
            .width(Length::Fill)
            .into()
    } else {
        let labels: Vec<String> = app
            .devices
            .devices
            .iter()
            .map(|device| device.name.clone())
            .collect();

        let ids: Vec<String> = app
            .devices
            .devices
            .iter()
            .map(|device| device.id.clone())
            .collect();

        let selected = app
            .devices
            .selected
            .as_ref()
            .and_then(|id| ids.iter().position(|item| item == id));

        widget::dropdown(labels, selected, move |index| {
            Message::SelectDevice(ids[index].clone())
        })
        .width(Length::Fill)
        .into()
    };

    let output_column = widget::column::with_capacity(2)
        .spacing(3)
        .width(Length::Fill)
        .push(widget::text::body("Output device").size(12))
        .push(
            widget::container(output_content)
                .width(Length::Fill)
                .height(Length::Fixed(32.0))
                .align_y(Alignment::Center)
                .padding([0, 8])
                .class(theme::control_style()),
        );

    let enabled = app.status.as_ref().is_some_and(|status| status.power);

    let power_label = if enabled {
        "Disable audio enhancement"
    } else {
        "Enable audio enhancement"
    };

    let power = widget::button::icon(widget::icon::from_name("system-shutdown-symbolic"))
        .icon_size(22)
        .name(power_label)
        .tooltip(power_label)
        .on_press_maybe(app.status.as_ref().map(|_| Message::TogglePower));

    let save = widget::button::icon(widget::icon::from_name("document-save-symbolic"))
        .icon_size(22)
        .name("Manage presets")
        .tooltip("Save and manage presets")
        .on_press(Message::OpenPresetManager);

    let settings = widget::button::icon(widget::icon::from_name("open-menu-symbolic"))
        .icon_size(22)
        .name("Settings")
        .tooltip("Settings")
        .on_press(Message::OpenSettings);

    let mut toolbar = widget::row::with_capacity(6)
        .spacing(10)
        .align_y(Alignment::End)
        .width(Length::Fill)
        .push(preset_column)
        .push(save)
        .push(output_column)
        .push(widget::container(power).class(theme::power_style(enabled)));

    if app
        .update_report
        .as_ref()
        .is_some_and(|report| report.available)
    {
        let update = widget::button::icon(widget::icon::from_name(
            "software-update-available-symbolic",
        ))
        .icon_size(20)
        .name("Software update available")
        .tooltip("A newer Cosmic Audio FX release is available")
        .on_press(Message::OpenUpdates);

        toolbar = toolbar.push(widget::container(update).class(theme::power_style(true)));
    }

    toolbar.push(settings).into()
}
