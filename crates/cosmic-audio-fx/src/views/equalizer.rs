// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::app::App;
use crate::message::Message;

use cosmic::iced::{Alignment, Length};
use cosmic::prelude::*;
use cosmic::widget;

pub fn view(app: &App) -> Element<'_, Message> {
    let content = widget::column::with_capacity(3)
        .spacing(8)
        .padding(10)
        .width(Length::Fill);

    let Some(status) = &app.status else {
        return content
            .push(widget::text::body("Equalizer").size(16))
            .push(widget::text::body("Engine disconnected"))
            .into();
    };

    let heading = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(8)
        .push(
            widget::text::title3("Equalizer")
                .size(16)
                .width(Length::Fill),
        )
        .push(widget::text::body(format!("{} bands", status.equalizer.num_bands)).size(12));

    let graph =
        widget::container(widget::text::body("Interactive equalizer in development").size(12))
            .width(Length::Fill)
            .height(Length::Fixed(190.0))
            .align_x(Alignment::Center)
            .align_y(Alignment::Center);

    content.push(heading).push(graph).into()
}
