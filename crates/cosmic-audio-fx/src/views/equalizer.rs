// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::app::App;
use crate::message::Message;

use cosmic::iced::Length;
use cosmic::prelude::*;
use cosmic::widget;

pub fn view(app: &App) -> Element<'_, Message> {
    let mut content = widget::column::with_capacity(6)
        .spacing(12)
        .padding(16)
        .width(Length::Fill);

    let Some(status) = &app.status else {
        return content
            .push(widget::text::title3("Equalizer"))
            .push(widget::text::body("Engine disconnected"))
            .into();
    };

    let eq = &status.equalizer;

    content = content.push(
        widget::row::with_capacity(2)
            .spacing(16)
            .push(widget::text::title3("Equalizer").width(Length::Fill))
            .push(widget::text::body(format!("{} bands", eq.num_bands))),
    );

    let mut bands = widget::row::with_capacity(eq.bands.len())
        .spacing(4)
        .width(Length::Fill);

    for band in &eq.bands {
        let frequency = if band.frequency >= 1000.0 {
            format!("{:.1}k", band.frequency / 1000.0)
        } else {
            format!("{:.0}", band.frequency)
        };

        let column = widget::column::with_capacity(2)
            .spacing(8)
            .align_x(cosmic::iced::Alignment::Center)
            .width(Length::Fill)
            .push(widget::text::body(format!("{:+.1}", band.gain)).size(10))
            .push(widget::text::body(frequency).size(10));

        bands = bands.push(column);
    }

    content = content
        .push(
            widget::container(bands)
                .height(Length::Fixed(160.0))
                .align_y(cosmic::iced::Alignment::Center)
                .width(Length::Fill),
        )
        .push(widget::text::body(format!(
            "Balance: {:+.0}   |   Master gain: {:+.0} dB",
            eq.balance, eq.master_gain,
        )))
        .push(widget::text::body(format!(
            "Filter Q: {:.1}   |   Volume leveling: {:.1}",
            eq.filter_q, eq.volume_leveling,
        )));

    content.into()
}
