// SPDX-License-Identifier: AGPL-3.0-or-later

mod effects;
mod equalizer;
mod settings;
mod status_bar;
mod toolbar;
mod visualizer;

use crate::app::App;
use crate::message::Message;
use crate::theme;

use cosmic::iced::Length;
use cosmic::prelude::*;
use cosmic::widget;

pub fn main_view(app: &App) -> Element<'_, Message> {
    if app.settings_open {
        return settings::view(app);
    }

    let mut content = widget::column::with_capacity(8)
        .spacing(8)
        .padding(8)
        .width(Length::Fill)
        .push(toolbar::view(app));

    if app.appearance.visualizer {
        content = content.push(visualizer::view(app));
    }

    if let Some(error) = &app.error {
        content = content.push(widget::text::body(error.as_str()));
    }

    let mut effect_panel = widget::column::with_capacity(2)
        .spacing(8)
        .padding(8)
        .width(Length::Fixed(200.0))
        .push(widget::text::title3("Audio Effects").size(16));

    if app.status.is_some() {
        effect_panel = effect_panel.push(effects::view(app));
    } else {
        if app.starting_engine {
            effect_panel = effect_panel.push(widget::text::body("Starting audio engine..."));
        } else {
            effect_panel = effect_panel
                .push(widget::text::body("Engine disconnected"))
                .push(widget::button::standard("Start engine").on_press(Message::StartEngine));
        }
    }

    let main_panels = widget::row::with_capacity(2)
        .spacing(8)
        .width(Length::Fill)
        .push(widget::container(effect_panel).class(theme::panel_style()))
        .push(
            widget::container(equalizer::view(app))
                .width(Length::Fill)
                .class(theme::panel_style()),
        );

    content = content.push(main_panels);

    widget::column::with_capacity(2)
        .width(Length::Fill)
        .height(Length::Fill)
        .push(widget::scrollable(content).height(Length::Fill))
        .push(status_bar::view(app))
        .into()
}
