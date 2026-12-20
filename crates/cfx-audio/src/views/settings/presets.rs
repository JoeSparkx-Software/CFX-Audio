// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::app::App;
use crate::message::{Message, PresetAction};
use crate::theme;

use cosmic::iced::Length;
use cosmic::prelude::*;
use cosmic::widget;

pub fn view(app: &App) -> Element<'_, Message> {
    let connected = app.status.is_some();

    let enabled = app.status.as_ref().is_some_and(|status| status.power);

    let available = connected && !app.preset_working && app.engine_action.is_none();

    let selected = app
        .status
        .as_ref()
        .and_then(|status| status.preset.as_deref());

    let custom = selected.and_then(|name| {
        app.presets
            .iter()
            .find(|preset| preset.name == name && !preset.factory)
    });

    let mut content = widget::column::with_capacity(10)
        .spacing(12)
        .width(Length::Fill);

    if let Some(action) = &app.preset_confirmation {
        let description = match action {
            PresetAction::Update(name) => {
                format!("Overwrite '{name}' with the current sound settings?")
            }

            PresetAction::Delete(name) => {
                format!("Delete '{name}'? This cannot be undone.")
            }

            _ => "Confirm preset operation?".into(),
        };

        return content
            .push(widget::text::title3("Confirm changes").size(18))
            .push(widget::text::body(description))
            .push(
                widget::row::with_capacity(2)
                    .spacing(8)
                    .push(
                        theme::suggested_button("Confirm")
                            .on_press_maybe(available.then_some(Message::ConfirmPresetAction)),
                    )
                    .push(theme::standard_button("Cancel").on_press(Message::CancelPresetAction)),
            )
            .into();
    }

    let current = selected.unwrap_or("Unsaved");

    let modified = app.status.as_ref().is_some_and(|status| status.modified);

    content = content
        .push(widget::text::body(format!(
            "Current preset: {current}{}",
            if modified { " *" } else { "" }
        )))
        .push(widget::text::title3("Save custom preset").size(18))
        .push(
            widget::text_input("New preset name", &app.preset_name)
                .on_input(Message::PresetNameChanged),
        );

    let name_valid = !app.preset_name.trim().is_empty()
        && app.preset_name == app.preset_name.trim()
        && app.preset_name.len() <= 80
        && !app
            .presets
            .iter()
            .any(|preset| preset.name == app.preset_name);

    content = content.push(
        theme::suggested_button("Save as new preset").on_press_maybe(
            (available && enabled && name_valid).then(|| {
                Message::RequestPresetAction(PresetAction::Create(app.preset_name.clone()))
            }),
        ),
    );

    content = content.push(widget::text::title3("Manage selected preset").size(18));

    if let Some(preset) = custom {
        let name = &preset.name;

        content = content
            .push(
                theme::standard_button("Overwrite with current settings").on_press_maybe(
                    (available && enabled)
                        .then(|| Message::RequestPresetAction(PresetAction::Update(name.clone()))),
                ),
            )
            .push(
                theme::standard_button("Rename to entered name").on_press_maybe(
                    (available && name_valid).then(|| {
                        Message::RequestPresetAction(PresetAction::Rename(
                            name.clone(),
                            app.preset_name.clone(),
                        ))
                    }),
                ),
            )
            .push(theme::standard_button("Delete preset").on_press_maybe(
                available.then(|| Message::RequestPresetAction(PresetAction::Delete(name.clone()))),
            ));
    } else {
        content = content.push(widget::text::body(
            "Select a custom preset to overwrite, rename or delete it.",
        ));
    }

    if !connected {
        content = content.push(widget::text::body("Audio engine disconnected"));
    } else if !enabled {
        content = content.push(widget::text::body(
            "Enable enhancement to save sound settings.",
        ));
    }

    if app.preset_working {
        content = content.push(widget::text::body("Saving changes..."));
    }

    if let Some(feedback) = &app.preset_feedback {
        content = content.push(widget::text::body(feedback.as_str()));
    }

    content.into()
}
