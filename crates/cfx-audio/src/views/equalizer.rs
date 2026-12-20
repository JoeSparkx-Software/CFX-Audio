// SPDX-License-Identifier: AGPL-3.0-or-later

mod geometry;
mod graph;

use crate::app::App;
use crate::message::Message;
use crate::theme;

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

    let resolutions = [5_usize, 10, 15, 20, 31];

    let labels: Vec<String> = resolutions
        .iter()
        .map(|count| format!("{count} bands"))
        .collect();

    let selected = resolutions
        .iter()
        .position(|count| *count == status.equalizer.num_bands);

    let resolution: Element<'_, Message> = crate::theme::dropdown(labels, selected, move |index| {
        Message::EqualizerResolutionChanged(resolutions[index])
    })
    .width(Length::Fixed(110.0))
    .into();

    let heading = widget::row::with_capacity(2)
        .align_y(Alignment::Center)
        .spacing(8)
        .push(
            widget::text::title3("Equalizer")
                .size(16)
                .width(Length::Fill),
        )
        .push(widget::container(resolution).class(theme::control_style()));

    let reset = widget::button::icon(widget::icon::from_name("edit-undo-symbolic"))
        .icon_size(16)
        .name("Reset equalizer")
        .tooltip("Restore default frequencies and reset all gains to 0 dB")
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
            min_frequency: band.min_frequency,
            max_frequency: band.max_frequency,
        })
        .collect();

    let graph = widget::Canvas::new(EqualizerGraph {
        palette: app.appearance.color_theme,
        bands,
        enabled: status.power,
    })
    .width(Length::Fill)
    .height(Length::Fixed(190.0));

    content.push(heading).push(graph).into()
}
