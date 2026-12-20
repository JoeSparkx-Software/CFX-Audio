// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::app::App;
use crate::appearance::Motion;
use crate::message::Message;
use crate::spectrum::BAND_COUNT;
use crate::theme;

use cosmic::iced::{Color, Length, Point, Rectangle, Size, mouse};

use cosmic::prelude::*;
use cosmic::widget;

use cosmic::widget::canvas::{Frame, Geometry, Path, Program, Stroke};

use cosmic::{Renderer, Theme};

struct SpectrumGraph {
    palette: theme::ColorTheme,
    reduced_motion: bool,
    levels: [f32; BAND_COUNT],
    peaks: [f32; BAND_COUNT],
}

fn band_color(position: f32, palette: theme::ColorTheme) -> Color {
    // Primary -> secondary -> primary.
    let blend = (1.0 - (position * 2.0 - 1.0).abs()).powf(0.75);

    let a = palette.colors().primary_color();
    let b = palette.colors().secondary_color();

    Color::from_rgb(
        a.r + (b.r - a.r) * blend,
        a.g + (b.g - a.g) * blend,
        a.b + (b.b - a.b) * blend,
    )
}

impl Program<Message, Theme, Renderer> for SpectrumGraph {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry<Renderer>> {
        let mut frame = Frame::new(renderer, bounds.size());

        let padding = 8.0;
        let width = bounds.width - padding * 2.0;
        let center = bounds.height / 2.0;

        if width <= 0.0 || center <= 4.0 {
            return vec![frame.into_geometry()];
        }

        let max_height = center - 4.0;

        let step = width / BAND_COUNT as f32;

        let bar_width = (step * 0.62).max(1.0);

        // Subtle baseline, visible even during silence.
        frame.stroke(
            &Path::line(
                Point::new(padding, center),
                Point::new(bounds.width - padding, center),
            ),
            Stroke::default().with_width(0.8).with_color(Color {
                a: 0.3,
                ..self.palette.colors().secondary_color()
            }),
        );

        for i in 0..BAND_COUNT {
            let position = i as f32 / (BAND_COUNT - 1) as f32;

            let color = band_color(position, self.palette);

            let x = padding + (i as f32 + 0.5) * step;

            let level = self.levels[i].clamp(0.0, 1.0).powf(1.5);

            let height = level * max_height;

            if height < 0.3 {
                continue;
            }

            if !self.reduced_motion {
                // Outer soft glow.
                frame.fill_rectangle(
                    Point::new(x - bar_width * 1.5, center - height),
                    Size::new(bar_width * 3.0, height * 1.7),
                    Color { a: 0.045, ..color },
                );

                // Inner glow.
                frame.fill_rectangle(
                    Point::new(x - bar_width, center - height),
                    Size::new(bar_width * 2.0, height),
                    Color { a: 0.12, ..color },
                );
            }

            // Primary frequency bar.
            frame.fill_rectangle(
                Point::new(x - bar_width / 2.0, center - height),
                Size::new(bar_width, height),
                Color { a: 0.95, ..color },
            );

            if !self.reduced_motion {
                // Mirrored reflection, fading away from
                // the central baseline.
                let reflection = height * 0.82;

                for segment in 0..4 {
                    let fraction = segment as f32 / 4.0;

                    frame.fill_rectangle(
                        Point::new(x - bar_width / 2.0, center + reflection * fraction),
                        Size::new(bar_width, reflection / 4.0),
                        Color {
                            a: 0.45 * (1.0 - fraction),
                            ..color
                        },
                    );
                }

                // Falling peak indicator.
                let peak = self.peaks[i].clamp(0.0, 1.0).powf(1.5);

                if peak - level > 0.025 {
                    let y = center - peak * max_height;

                    frame.fill_rectangle(
                        Point::new(x - bar_width / 2.0, y),
                        Size::new(bar_width, 1.0),
                        Color { a: 0.6, ..color },
                    );
                }
            }
        }

        vec![frame.into_geometry()]
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let content: Element<'_, Message> = if app.status.is_none() {
        widget::text::body("Audio engine disconnected").into()
    } else {
        widget::Canvas::new(SpectrumGraph {
            palette: app.appearance.color_theme,
            reduced_motion: app.appearance.motion == Motion::Reduced,
            levels: app.spectrum.levels,
            peaks: app.spectrum.peaks,
        })
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    };

    widget::container(content)
        .class(theme::panel_style())
        .width(Length::Fill)
        .height(Length::Fixed(100.0))
        .align_x(cosmic::iced::Alignment::Center)
        .align_y(cosmic::iced::Alignment::Center)
        .into()
}
