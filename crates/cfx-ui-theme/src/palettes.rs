// SPDX-License-Identifier: AGPL-3.0-or-later

use cosmic::iced::Color;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColorTheme {
    #[default]
    Original,
    Cosmic,
    Mint,
    Ubuntu,
    Fedora,
    Arch,
    OpenSuse,
    Debian,
    CrimsonBlue,
    Monochrome,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemeColors {
    pub primary: u32,
    pub secondary: u32,
}

impl ThemeColors {
    pub fn primary_color(self) -> Color {
        rgb(self.primary)
    }

    pub fn secondary_color(self) -> Color {
        rgb(self.secondary)
    }
}

fn rgb(value: u32) -> Color {
    Color::from_rgb(
        ((value >> 16) & 0xff) as f32 / 255.0,
        ((value >> 8) & 0xff) as f32 / 255.0,
        (value & 0xff) as f32 / 255.0,
    )
}

impl ColorTheme {
    pub const ALL: [Self; 10] = [
        Self::Original,
        Self::Cosmic,
        Self::Mint,
        Self::Ubuntu,
        Self::Fedora,
        Self::Arch,
        Self::OpenSuse,
        Self::Debian,
        Self::CrimsonBlue,
        Self::Monochrome,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Original => "CFX Original",
            Self::Cosmic => "Cosmic",
            Self::Mint => "Mint",
            Self::Ubuntu => "Ubuntu",
            Self::Fedora => "Fedora",
            Self::Arch => "Arch",
            Self::OpenSuse => "openSUSE",
            Self::Debian => "Debian",
            Self::CrimsonBlue => "Crimson & Blue",
            Self::Monochrome => "Monochrome",
        }
    }

    pub fn colors(self) -> ThemeColors {
        let (primary, secondary) = match self {
            Self::Original => (0xED65B0, 0x56E6FF),
            Self::Cosmic => (0x62C8D5, 0xFFB86B),
            Self::Mint => (0x8BCF78, 0xB5BFC9),
            Self::Ubuntu => (0xF28B50, 0xC1A0E8),
            Self::Fedora => (0x78A9EF, 0xB9DFFF),
            Self::Arch => (0x38B6E9, 0xA9C5D7),
            Self::OpenSuse => (0x73C989, 0xC2E990),
            Self::Debian => (0xEC6289, 0xBCC5D3),
            Self::CrimsonBlue => (0xF56868, 0x659EFF),
            Self::Monochrome => (0xC2C9D3, 0xF1F4F8),
        };

        ThemeColors { primary, secondary }
    }

    /// Recolour the original CFX Audio logo without changing
    /// its shape, dimensions or geometry.
    pub fn logo_svg(self) -> String {
        let colors = self.colors();

        include_str!("../../../assets/icons/cfx-audio.svg")
            .replace("#ED65B0", &format!("#{:06X}", colors.primary))
            .replace("#56E6FF", &format!("#{:06X}", colors.secondary))
    }
}

/// Read the saved colour theme shared by desktop integrations.
pub fn load_saved_theme() -> std::io::Result<ColorTheme> {
    use std::io::Read;
    use std::path::PathBuf;

    #[derive(Deserialize)]
    struct Preferences {
        version: u32,
        #[serde(default)]
        color_theme: ColorTheme,
    }

    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .filter(|path| path.is_absolute())
                .map(|path| path.join(".config"))
        })
        .ok_or_else(|| std::io::Error::other("Unable to locate configuration"))?;

    let path = base.join("cfx-audio/appearance.json");

    let file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(ColorTheme::default());
        }
        Err(error) => return Err(error),
    };

    let mut data = Vec::new();
    file.take(65_537).read_to_end(&mut data)?;

    if data.len() > 65_536 {
        return Err(std::io::Error::other("Appearance configuration too large"));
    }

    let preferences: Preferences = serde_json::from_slice(&data).map_err(std::io::Error::other)?;

    if preferences.version != 1 {
        return Err(std::io::Error::other(
            "Unsupported appearance configuration version",
        ));
    }

    Ok(preferences.color_theme)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_is_default() {
        assert_eq!(ColorTheme::default(), ColorTheme::Original);
    }

    #[test]
    fn original_logo_is_unchanged() {
        assert_eq!(
            ColorTheme::Original.logo_svg(),
            include_str!("../../../assets/icons/cfx-audio.svg")
        );
    }

    #[test]
    fn every_theme_recolours_logo() {
        for theme in ColorTheme::ALL {
            let colors = theme.colors();
            let svg = theme.logo_svg();

            assert!(svg.contains(&format!("#{:06X}", colors.primary)));
            assert!(svg.contains(&format!("#{:06X}", colors.secondary)));
        }
    }

    #[test]
    fn theme_colors_are_valid() {
        for theme in ColorTheme::ALL {
            let colors = theme.colors();

            assert!(colors.primary <= 0xFFFFFF);
            assert!(colors.secondary <= 0xFFFFFF);
        }
    }
}
