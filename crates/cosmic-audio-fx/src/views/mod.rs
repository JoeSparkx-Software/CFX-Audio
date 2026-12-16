// SPDX-License-Identifier: AGPL-3.0-or-later

mod effects;
mod equalizer;
mod status_bar;
mod toolbar;
mod visualizer;

use crate::app::App;
use crate::message::Message;

use cosmic::iced::{Alignment, Length};
use cosmic::prelude::*;
use cosmic::widget;

pub fn main_view(app: &App) -> Element<'_, Message> {
    let mut refresh = widget::button::suggested("Refresh");

    if !app.busy {
        refresh = refresh.on_press(Message::Refresh);
    }

    let enabled = app.status.as_ref().is_some_and(|status| status.power);

    let mut power = widget::button::suggested(if enabled { "Power On" } else { "Power Off" });

    if app.status.is_some() && !app.busy {
        power = power.on_press(Message::SetPower(!enabled));
    }

    let heading = widget::row::with_capacity(3)
        .spacing(12)
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .push(widget::text::title2("Cosmic Audio FX").width(Length::Fill))
        .push(refresh)
        .push(power);

    let mut content = widget::column::with_capacity(8)
        .spacing(16)
        .padding(20)
        .width(Length::Fill)
        .push(heading)
        .push(toolbar::view(app))
        .push(visualizer::view(app));

    if let Some(error) = &app.error {
        content = content.push(widget::text::body(error.as_str()));
    }

    let mut effect_panel = widget::column::with_capacity(2)
        .spacing(16)
        .padding(16)
        .width(Length::Fixed(250.0))
        .push(widget::text::title3("Audio Effects"));

    if app.status.is_some() {
        effect_panel = effect_panel.push(effects::view(app));
    } else {
        effect_panel = effect_panel.push(widget::text::body("Engine disconnected"));
    }

    let main_panels = widget::row::with_capacity(2)
        .spacing(16)
        .width(Length::Fill)
        .push(effect_panel)
        .push(equalizer::view(app));

    content = content.push(main_panels);

    widget::column::with_capacity(2)
        .width(Length::Fill)
        .height(Length::Fill)
        .push(widget::scrollable(content).height(Length::Fill))
        .push(status_bar::view(app))
        .into()
}
