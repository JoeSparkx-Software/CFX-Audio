// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::app::App;
use crate::message::Message;
use crate::theme;

use cosmic::iced::{Alignment, Length};
use cosmic::prelude::*;
use cosmic::widget;

pub fn view(app: &App) -> Element<'_, Message> {
    let description = if app.status.is_some() {
        "Awaiting spectrum telemetry implementation"
    } else {
        "Audio engine disconnected"
    };

    let content = widget::column::with_capacity(2)
        .spacing(8)
        .align_x(Alignment::Center)
        .push(widget::text::title3("Audio Spectrum").size(16))
        .push(widget::text::body(description));

    widget::container(content)
        .class(theme::panel_style())
        .width(Length::Fill)
        .height(Length::Fixed(100.0))
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .into()
}
