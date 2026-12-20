// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::app::App;
use crate::message::Message;
use crate::theme;

use cosmic::iced::Length;
use cosmic::prelude::*;
use cosmic::widget;

use cfx_audio_core::Effect;

pub fn view(app: &App) -> Element<'_, Message> {
    let mut content = widget::column::with_capacity(10)
        .spacing(2)
        .width(Length::Fill);

    let enabled = app.status.as_ref().is_some_and(|status| status.power);

    for (index, effect) in Effect::ALL.into_iter().enumerate() {
        let value = app.effect_values[index];

        content = content.push(
            widget::row::with_capacity(2)
                .spacing(8)
                .push(
                    widget::text::body(effect.label())
                        .size(12)
                        .width(Length::Fill),
                )
                .push(widget::text::body(format!("{:.0}%", value * 10.0)).size(12)),
        );

        if enabled {
            content = content.push(
                widget::slider(0.0..=10.0, value, move |value| {
                    Message::EffectChanged(effect, value)
                })
                .step(0.1_f32)
                .height(18)
                .class(theme::slider_style(app.appearance.color_theme))
                .width(Length::Fill),
            );
        } else {
            content = content.push(
                widget::container(widget::text::body("Bypassed").size(11))
                    .height(18)
                    .width(Length::Fill),
            );
        }
    }

    content.into()
}
