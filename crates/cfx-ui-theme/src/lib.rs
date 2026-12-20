// SPDX-License-Identifier: AGPL-3.0-or-later

use cosmic::cosmic_theme::{
    Density, Roundness, ThemeBuilder,
    palette::{Srgb, Srgba},
};

use cosmic::Theme;
use cosmic::iced::{Background, Border, Color};
use cosmic::widget::{container, slider};

use std::rc::Rc;
use std::sync::Arc;

// CFX Audio design tokens.

pub const BACKGROUND: Color = Color::from_rgb(14.0 / 255.0, 19.0 / 255.0, 28.0 / 255.0);

pub const PANEL: Color = Color::from_rgb(22.0 / 255.0, 29.0 / 255.0, 41.0 / 255.0);

pub const BORDER: Color = Color::from_rgb(52.0 / 255.0, 62.0 / 255.0, 80.0 / 255.0);

pub const MAGENTA: Color = Color::from_rgb(237.0 / 255.0, 101.0 / 255.0, 176.0 / 255.0);

pub const CYAN: Color = Color::from_rgb(86.0 / 255.0, 230.0 / 255.0, 1.0);

pub const TEXT: Color = Color::from_rgb(232.0 / 255.0, 236.0 / 255.0, 245.0 / 255.0);

pub const MUTED: Color = Color::from_rgb(119.0 / 255.0, 129.0 / 255.0, 148.0 / 255.0);

pub const TRACK: Color = Color::from_rgb(57.0 / 255.0, 66.0 / 255.0, 84.0 / 255.0);

pub const PANEL_RADIUS: f32 = 8.0;

fn rgb(color: Color) -> Srgb {
    Srgb::new(color.r, color.g, color.b)
}

fn rgba(color: Color) -> Srgba {
    Srgba::new(color.r, color.g, color.b, color.a)
}

pub fn application_theme(palette: ColorTheme) -> Theme {
    let colors = palette.colors();
    let mut theme = ThemeBuilder::dark()
        .bg_color(rgba(BACKGROUND))
        .primary_container_bg(rgba(PANEL))
        .accent(rgb(colors.primary_color()))
        .success(rgb(colors.secondary_color()))
        .neutral_tint(rgb(TRACK))
        .spacing(Density::Compact.into())
        .corner_radii(Roundness::SlightlyRound.into())
        .build();

    theme.name = "CFX Audio".into();

    Theme::custom(Arc::new(theme))
}

pub fn panel_style<'a>() -> cosmic::theme::Container<'a> {
    cosmic::theme::Container::custom(|_| container::Style {
        background: Some(Background::Color(PANEL)),
        text_color: Some(TEXT),
        icon_color: Some(TEXT),

        border: Border {
            color: BORDER,
            width: 1.0,
            radius: PANEL_RADIUS.into(),
        },

        ..Default::default()
    })
}

pub fn slider_style(palette: ColorTheme) -> cosmic::theme::iced::Slider {
    let colors = palette.colors();
    let primary = colors.primary_color();
    let secondary = colors.secondary_color();

    let hover = Color::from_rgb(
        primary.r + (1.0 - primary.r) * 0.22,
        primary.g + (1.0 - primary.g) * 0.22,
        primary.b + (1.0 - primary.b) * 0.22,
    );

    cosmic::theme::iced::Slider::Custom {
        active: Rc::new(move |_| slider_appearance(primary)),
        hovered: Rc::new(move |_| slider_appearance(hover)),
        dragging: Rc::new(move |_| slider_appearance(secondary)),
    }
}

fn slider_appearance(accent: Color) -> slider::Style {
    slider::Style {
        rail: slider::Rail {
            backgrounds: (Background::Color(accent), Background::Color(TRACK)),

            border: Border {
                radius: 2.0.into(),
                ..Default::default()
            },

            width: 3.0,
        },

        handle: slider::Handle {
            shape: slider::HandleShape::Rectangle {
                height: 12,
                width: 12,
                border_radius: 6.0.into(),
            },

            background: Background::Color(accent),
            border_color: PANEL,
            border_width: 1.0,
        },

        breakpoint: slider::Breakpoint { color: TEXT },
    }
}

pub fn power_style<'a>(enabled: bool, palette: ColorTheme) -> cosmic::theme::Container<'a> {
    cosmic::theme::Container::custom(move |_| {
        let color = if enabled {
            palette.colors().secondary_color()
        } else {
            MUTED
        };

        container::Style {
            icon_color: Some(color),
            text_color: Some(color),

            border: Border {
                color,
                width: 1.0,
                radius: 8.0.into(),
            },

            ..Default::default()
        }
    })
}

pub fn control_style<'a>() -> cosmic::theme::Container<'a> {
    cosmic::theme::Container::custom(|_| container::Style {
        background: Some(Background::Color(PANEL)),
        text_color: Some(TEXT),
        icon_color: Some(TEXT),

        border: Border {
            color: BORDER,
            width: 1.0,
            radius: 6.0.into(),
        },

        ..Default::default()
    })
}

pub fn standard_button<'a, Message>(
    label: impl Into<std::borrow::Cow<'a, str>>,
) -> cosmic::widget::button::TextButton<'a, Message> {
    cosmic::widget::button::standard(label)
        .height(cosmic::iced::Length::Fixed(30.0))
        .padding(cosmic::iced::Padding::from([0, 12]))
}

pub fn suggested_button<'a, Message>(
    label: impl Into<std::borrow::Cow<'a, str>>,
) -> cosmic::widget::button::TextButton<'a, Message> {
    cosmic::widget::button::suggested(label)
        .height(cosmic::iced::Length::Fixed(30.0))
        .padding(cosmic::iced::Padding::from([0, 12]))
}

/// Consistent outlined dropdown for CFX Audio interfaces.
pub fn dropdown<'a, S, Message>(
    selections: impl Into<std::borrow::Cow<'a, [S]>>,
    selected: Option<usize>,
    on_selected: impl Fn(usize) -> Message + Send + Sync + 'static,
) -> cosmic::widget::Container<'a, Message, Theme, cosmic::Renderer>
where
    S: AsRef<str> + Clone + Send + Sync + 'static,
    Message: Clone + 'static,
{
    cosmic::widget::container(
        cosmic::widget::dropdown(selections, selected, on_selected)
            .width(cosmic::iced::Length::Fill),
    )
    .width(cosmic::iced::Length::Fill)
    .padding(1)
    .class(cosmic::theme::Container::custom(|_| container::Style {
        background: Some(Background::Color(PANEL)),
        border: Border {
            color: Color::from_rgb(86.0 / 255.0, 100.0 / 255.0, 124.0 / 255.0),
            width: 1.0,
            radius: 6.0.into(),
        },
        ..Default::default()
    }))
}

pub mod palettes;
pub use palettes::{ColorTheme, ThemeColors};
