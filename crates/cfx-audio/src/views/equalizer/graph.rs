// SPDX-License-Identifier: AGPL-3.0-or-later

use super::geometry::{frequency_to_position, gain_to_position};

use super::geometry::{position_to_frequency, position_to_gain};
use crate::message::Message;
use crate::theme;
use cosmic::widget::canvas::{Action, Event};
use std::time::{Duration, Instant};

use cosmic::iced::{Color, Pixels, Point, Rectangle, mouse};

use cosmic::widget::canvas::{Frame, Geometry, Path, Program, Stroke, Text};

use cosmic::{Renderer, Theme};

#[derive(Debug, Clone)]
pub struct Band {
    pub index: usize,
    pub frequency: f32,
    pub gain: f32,
    pub min_frequency: f32,
    pub max_frequency: f32,
}

pub struct EqualizerGraph {
    pub palette: theme::ColorTheme,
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

#[derive(Default)]
pub struct GraphState {
    hovered: Option<usize>,
    dragging: Option<(usize, usize)>,
    drag_offset: (f32, f32),
    last_click: Option<(usize, Instant, Point)>,
}

impl EqualizerGraph {
    fn band_position(&self, band: &Band, bounds: Rectangle) -> Point {
        let width = (bounds.width - 48.0).max(1.0);
        let height = (bounds.height - 38.0).max(1.0);

        Point::new(
            30.0 + frequency_to_position(band.frequency) * width,
            12.0 + gain_to_position(band.gain) * height,
        )
    }

    fn hit_test(&self, position: Point, bounds: Rectangle) -> Option<usize> {
        self.bands
            .iter()
            .map(|band| {
                let point = self.band_position(band, bounds);

                let distance = (position.x - point.x).powi(2) + (position.y - point.y).powi(2);

                (band.index, distance)
            })
            .filter(|(_, distance)| *distance <= 100.0)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(index, _)| index)
    }

    fn drag_gain(&self, position: Point, bounds: Rectangle) -> f32 {
        let height = (bounds.height - 38.0).max(1.0);
        let normalized = (position.y - 12.0) / height;

        (position_to_gain(normalized) * 10.0).round() / 10.0
    }
}

impl Program<Message, Theme, Renderer> for EqualizerGraph {
    type State = GraphState;

    fn update(
        &self,
        state: &mut Self::State,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        if !self.enabled {
            state.dragging = None;
            state.hovered = None;
            return None;
        }

        // Cancel a drag if the EQ resolution changed.
        if state
            .dragging
            .is_some_and(|(_, count)| count != self.bands.len())
        {
            state.dragging = None;
        }

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let position = cursor.position_in(bounds)?;

                let index = self.hit_test(position, bounds)?;

                let now = Instant::now();

                let double_click = state.last_click.is_some_and(|(previous, time, point)| {
                    previous == index
                        && now.duration_since(time) <= Duration::from_millis(350)
                        && (position.x - point.x).powi(2) + (position.y - point.y).powi(2) <= 36.0
                });

                state.hovered = Some(index);

                if double_click {
                    state.dragging = None;
                    state.last_click = None;

                    return Some(
                        Action::publish(Message::EqualizerGainChanged(
                            self.bands.len(),
                            index,
                            0.0,
                        ))
                        .and_capture(),
                    );
                }

                state.last_click = Some((index, now, position));

                let band = self.bands.iter().find(|band| band.index == index)?;

                let point = self.band_position(band, bounds);

                state.drag_offset = (point.x - position.x, point.y - position.y);

                state.dragging = Some((index, self.bands.len()));

                Some(Action::publish(Message::EqualizerRedraw).and_capture())
            }

            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                if let Some((index, count)) = state.dragging {
                    let local = Point::new(
                        position.x - bounds.x + state.drag_offset.0,
                        position.y - bounds.y + state.drag_offset.1,
                    );

                    let band = self.bands.iter().find(|band| band.index == index)?;

                    let width = (bounds.width - 48.0).max(1.0);

                    let gain = self.drag_gain(local, bounds);

                    let frequency = position_to_frequency((local.x - 30.0) / width)
                        .round()
                        .clamp(band.min_frequency, band.max_frequency);

                    return Some(
                        Action::publish(Message::EqualizerBandChanged(
                            count, index, gain, frequency,
                        ))
                        .and_capture(),
                    );
                }

                let hovered = cursor
                    .position_in(bounds)
                    .and_then(|p| self.hit_test(p, bounds));

                if hovered != state.hovered {
                    state.hovered = hovered;

                    return Some(Action::publish(Message::EqualizerRedraw));
                }

                None
            }

            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.dragging.take().is_some() {
                    return Some(Action::publish(Message::EqualizerRedraw).and_capture());
                }

                None
            }

            Event::Mouse(mouse::Event::CursorLeft) => {
                state.dragging = None;
                state.hovered = None;

                Some(Action::publish(Message::EqualizerRedraw))
            }

            _ => None,
        }
    }

    fn mouse_interaction(
        &self,
        state: &Self::State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if !self.enabled {
            return mouse::Interaction::default();
        }

        if state.dragging.is_some()
            || cursor
                .position_in(bounds)
                .and_then(|p| self.hit_test(p, bounds))
                .is_some()
        {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        state: &Self::State,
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
            self.palette.colors().primary_color()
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

        // Draw normal, hovered and active control points.
        let radius = if self.bands.len() > 20 { 3.5 } else { 4.5 };

        for (band, point) in self.bands.iter().zip(&points) {
            let active = self.enabled
                && (state.hovered == Some(band.index)
                    || state.dragging.is_some_and(|(index, _)| index == band.index));

            let color = if active {
                self.palette.colors().secondary_color()
            } else {
                accent
            };

            if active {
                frame.fill(
                    &Path::circle(*point, radius + 5.0),
                    Color { a: 0.12, ..color },
                );
            }

            let handle = Path::circle(*point, if active { radius + 1.5 } else { radius });

            frame.fill(&handle, theme::PANEL);

            frame.stroke(&handle, Stroke::default().with_width(1.8).with_color(color));

            if active {
                let label_x = (point.x - 45.0).clamp(left, (right - 100.0).max(left));

                let label_y = if point.y - 22.0 > top {
                    point.y - 22.0
                } else {
                    point.y + 10.0
                };

                frame.fill_text(Text {
                    content: format!("{} Hz  {:+.1} dB", band.frequency.round(), band.gain,),
                    position: Point::new(label_x, label_y),
                    color: self.palette.colors().secondary_color(),
                    size: Pixels(11.0),
                    ..Text::default()
                });
            }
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
