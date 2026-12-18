// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::app::App;
use crate::message::Message;

use cosmic::iced::{Alignment, Length};
use cosmic::prelude::*;
use cosmic::widget;

pub fn view(app: &App) -> Element<'_, Message> {
    let connection = if app.starting_engine {
        "Starting audio engine..."
    } else if app.error.is_some() {
        "Request failed"
    } else if app.status.is_some() {
        "Engine connected"
    } else if app.busy {
        "Connecting..."
    } else {
        "Disconnected"
    };

    let enhancement = match &app.status {
        Some(status) if status.power => "Enhancement On",
        Some(_) => "Enhancement Off",
        None => "Enhancement unavailable",
    };

    let preset = app
        .status
        .as_ref()
        .and_then(|status| status.preset.as_deref())
        .unwrap_or("None");

    let modified = if app.status.as_ref().is_some_and(|status| status.modified) {
        "Modified"
    } else {
        ""
    };

    widget::row::with_capacity(5)
        .spacing(12)
        .padding(4)
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .push(widget::text::body(enhancement))
        .push(widget::text::body(format!("Preset: {preset}")))
        .push(widget::text::body(modified))
        .push(widget::text::body(connection).width(Length::Fill))
        .push(widget::text::body(concat!("v", env!("CARGO_PKG_VERSION"))))
        .into()
}
