// SPDX-License-Identifier: AGPL-3.0-or-later

use super::geometry::{frequency_to_position, gain_to_position};

use crate::message::Message;
use crate::theme;

use cosmic::iced::{Color, Pixels, Point, Rectangle, mouse};

use cosmic::widget::canvas::{Frame, Geometry, Path, Program, Stroke, Text};

use cosmic::{Renderer, Theme};

#[derive(Debug, Clone)]
pub struct Band {
    pub frequency: f32,
    pub gain: f32,
}

pub struct EqualizerGraph {
    pub bands: Vec<Band>,
    pub enabled: bool,
}

fn frequency_label(frequency: f32) -> String {
    if frequency >= 1000.0 {
        let value = frequency / 1000.0;

        if (value - value.round()).abs() < 0.05 {
            format!("{value:.0}k")
        } else {
            format!("{value:.1}k")
        }
    } else {
        format!("{frequency:.0}")
    }
}

impl Program<Message, Theme, Renderer> for EqualizerGraph {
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

        let left = 30.0;
        let right = bounds.width - 18.0;
        let top = 12.0;
        let bottom = bounds.height - 26.0;

        let width = right - left;
        let height = bottom - top;

        if width <= 0.0 || height <= 0.0 {
            return vec![frame.into_geometry()];
        }

        let grid_color = Color {
            a: 0.24,
            ..theme::MUTED
        };

        let zero_color = Color {
            a: 0.65,
            ..theme::MUTED
        };

        // Horizontal gain grid.
        for gain in [12.0_f32, 6.0, 0.0, -6.0, -12.0] {
            let y = top + gain_to_position(gain) * height;

            frame.stroke(
                &Path::line(Point::new(left, y), Point::new(right, y)),
                Stroke::default()
                    .with_width(1.0)
                    .with_color(if gain == 0.0 { zero_color } else { grid_color }),
            );

            frame.fill_text(Text {
                content: if gain > 0.0 {
                    format!("+{gain:.0}")
                } else {
                    format!("{gain:.0}")
                },
                position: Point::new(2.0, y - 6.0),
                color: theme::MUTED,
                size: Pixels(10.0),
                ..Text::default()
            });
        }

        // Convert the current engine settings into graph points.
        let points: Vec<Point> = self
            .bands
            .iter()
            .map(|band| {
                Point::new(
                    left + frequency_to_position(band.frequency) * width,
                    top + gain_to_position(band.gain) * height,
                )
            })
            .collect();

        // Vertical frequency guides.
        for point in &points {
            frame.stroke(
                &Path::line(Point::new(point.x, top), Point::new(point.x, bottom)),
                Stroke::default().with_width(1.0).with_color(grid_color),
            );
        }

        let accent = if self.enabled {
            theme::MAGENTA
        } else {
            theme::MUTED
        };

        // Shaded area and connecting curve.
        if let Some(first) = points.first() {
            let area = Path::new(|builder| {
                builder.move_to(Point::new(first.x, bottom));

                for point in &points {
                    builder.line_to(*point);
                }

                if let Some(last) = points.last() {
                    builder.line_to(Point::new(last.x, bottom));
                }

                builder.close();
            });

            frame.fill(&area, Color { a: 0.07, ..accent });

            let curve = Path::new(|builder| {
                builder.move_to(*first);

                for point in points.iter().skip(1) {
                    builder.line_to(*point);
                }
            });

            frame.stroke(&curve, Stroke::default().with_width(1.8).with_color(accent));
        }

        // Draw the individual band handles.
        let radius = if self.bands.len() > 20 { 3.5 } else { 4.5 };

        for point in &points {
            let handle = Path::circle(*point, radius);

            frame.fill(&handle, theme::PANEL);

            frame.stroke(
                &handle,
                Stroke::default().with_width(1.8).with_color(accent),
            );
        }

        // Frequency labels: omit intermediate labels when crowded.
        let mut previous_label_x = None;

        for (index, band) in self.bands.iter().enumerate() {
            let x = points[index].x;

            if previous_label_x.is_some_and(|previous: f32| x - previous < 38.0) {
                continue;
            }

            frame.fill_text(Text {
                content: frequency_label(band.frequency),
                position: Point::new(x - 9.0, bottom + 9.0),
                color: theme::MUTED,
                size: Pixels(10.0),
                ..Text::default()
            });

            previous_label_x = Some(x);
        }

        // Small dB indicator in the upper-left corner.
        frame.fill_text(Text {
            content: "dB".into(),
            position: Point::new(2.0, 0.0),
            color: theme::MUTED,
            size: Pixels(9.0),
            ..Text::default()
        });

        vec![frame.into_geometry()]
    }
}
