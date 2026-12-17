// SPDX-License-Identifier: AGPL-3.0-or-later

mod geometry;
mod graph;

use crate::app::App;
use crate::message::Message;

use cosmic::iced::{Alignment, Length};
use cosmic::prelude::*;
use cosmic::widget;

use graph::{Band, EqualizerGraph};

pub fn view(app: &App) -> Element<'_, Message> {
    let content = widget::column::with_capacity(2)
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

    let reset = widget::button::icon(widget::icon::from_name("edit-undo-symbolic"))
        .icon_size(16)
        .name("Reset equalizer")
        .tooltip("Reset all band gains to 0 dB")
        .on_press_maybe(status.power.then_some(Message::ResetEqualizer));

    let heading = heading.push(reset);

    let bands = status
        .equalizer
        .bands
        .iter()
        .map(|band| Band {
            index: band.index,
            frequency: band.frequency,
            gain: band.gain,
        })
        .collect();

    let graph = widget::Canvas::new(EqualizerGraph {
        bands,
        enabled: status.power,
    })
    .width(Length::Fill)
    .height(Length::Fixed(190.0));

    content.push(heading).push(graph).into()
}
