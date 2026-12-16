// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::app::App;
use crate::message::Message;

use cosmic::iced::Length;
use cosmic::prelude::*;
use cosmic::widget;

use cosmic_audio_core::Effect;

pub fn view(app: &App) -> Element<'_, Message> {
    let mut content = widget::column::with_capacity(12)
        .spacing(8)
        .width(Length::Fill);

    for (index, effect) in Effect::ALL.into_iter().enumerate() {
        let value = app.effect_values[index];

        content = content.push(
            widget::row::with_capacity(2)
                .spacing(12)
                .push(widget::text::body(effect.label()).width(Length::Fill))
                .push(widget::text::body(format!("{value:.1}"))),
        );

        content = content.push(
            widget::slider(0.0..=10.0, value, move |value| {
                Message::EffectChanged(effect, value)
            })
            .step(0.1_f32)
            .width(Length::Fill),
        );
    }

    let mut apply = widget::button::suggested("Apply effects");

    if app.dirty && !app.busy {
        apply = apply.on_press(Message::ApplyEffects);
    }

    content.push(apply).into()
}
