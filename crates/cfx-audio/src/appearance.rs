// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::renderer::RendererMode;
use serde::{Deserialize, Serialize};

use std::{
    env,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

const VERSION: u32 = 1;
const MAX_SIZE: u64 = 65_536;

static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Motion {
    #[default]
    Smooth,
    Balanced,
    Reduced,
}

impl Motion {
    pub const ALL: [Self; 3] = [Self::Smooth, Self::Balanced, Self::Reduced];

    pub fn label(self) -> &'static str {
        match self {
            Self::Smooth => "Smooth",
            Self::Balanced => "Balanced",
            Self::Reduced => "Reduced motion",
        }
    }

    pub fn frame_interval(self) -> Duration {
        Duration::from_millis(match self {
            Self::Smooth => 16,
            Self::Balanced => 33,
            Self::Reduced => 66,
        })
    }

    pub fn request_interval(self) -> Duration {
        self.frame_interval() * 2
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    version: u32,
    pub visualizer: bool,
    pub motion: Motion,
    pub renderer: RendererMode,
    pub color_theme: cfx_ui_theme::ColorTheme,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            version: VERSION,
            visualizer: true,
            motion: Motion::Smooth,
            renderer: RendererMode::Automatic,
            color_theme: cfx_ui_theme::ColorTheme::Original,
        }
    }
}

pub fn config_directory() -> io::Result<PathBuf> {
    let base = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| {
            env::var_os("HOME")
                .map(PathBuf::from)
                .filter(|path| path.is_absolute())
                .map(|path| path.join(".config"))
        })
        .ok_or_else(|| io::Error::other("Unable to determine configuration directory"))?;

    Ok(base.join("cfx-audio"))
}

impl Appearance {
    pub fn path() -> io::Result<PathBuf> {
        Ok(config_directory()?.join("appearance.json"))
    }

    pub fn load(path: &Path) -> io::Result<Self> {
        let file = match File::open(path) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(Self::default());
            }
            Err(error) => return Err(error),
        };

        let mut data = Vec::new();
        file.take(MAX_SIZE + 1).read_to_end(&mut data)?;

        if data.len() as u64 > MAX_SIZE {
            return Err(io::Error::other("Appearance configuration too large"));
        }

        let preferences: Self = serde_json::from_slice(&data).map_err(io::Error::other)?;

        if preferences.version != VERSION {
            return Err(io::Error::other(
                "Unsupported appearance configuration version",
            ));
        }

        Ok(preferences)
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        let parent = path
            .parent()
            .ok_or_else(|| io::Error::other("Invalid appearance configuration path"))?;

        fs::create_dir_all(parent)?;

        let data = serde_json::to_vec_pretty(self).map_err(io::Error::other)?;

        // Write to a unique file in the same directory.
        let (temporary, mut file) = loop {
            let sequence = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);

            let temporary =
                parent.join(format!(".appearance-{}-{sequence}.tmp", std::process::id(),));

            match OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&temporary)
            {
                Ok(file) => break (temporary, file),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                    continue;
                }
                Err(error) => return Err(error),
            }
        };

        let result = (|| {
            file.write_all(&data)?;
            file.write_all(b"\n")?;
            file.sync_all()?;
            drop(file);

            fs::rename(&temporary, path)
        })();

        if result.is_err() {
            let _ = fs::remove_file(&temporary);
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestDirectory(PathBuf);

    impl TestDirectory {
        fn new() -> Self {
            let sequence = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);

            let path =
                env::temp_dir().join(format!("cafx-appearance-{}-{sequence}", std::process::id(),));

            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn missing_file_uses_defaults() {
        let directory = TestDirectory::new();
        let path = directory.0.join("appearance.json");

        assert_eq!(Appearance::load(&path).unwrap(), Appearance::default());
    }

    #[test]
    fn preferences_survive_reopening() {
        let directory = TestDirectory::new();
        let path = directory.0.join("appearance.json");

        let preferences = Appearance {
            visualizer: false,
            motion: Motion::Reduced,
            ..Appearance::default()
        };

        preferences.save(&path).unwrap();

        assert_eq!(Appearance::load(&path).unwrap(), preferences);
    }

    #[test]
    fn existing_preferences_replaced() {
        let directory = TestDirectory::new();
        let path = directory.0.join("appearance.json");

        Appearance::default().save(&path).unwrap();

        let preferences = Appearance {
            motion: Motion::Balanced,
            ..Appearance::default()
        };

        preferences.save(&path).unwrap();

        assert_eq!(Appearance::load(&path).unwrap(), preferences);

        assert_eq!(fs::read_dir(&directory.0).unwrap().count(), 1);
    }

    #[test]
    fn invalid_json_preserved() {
        let directory = TestDirectory::new();
        let path = directory.0.join("appearance.json");

        fs::write(&path, "{ broken json").unwrap();

        assert!(Appearance::load(&path).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "{ broken json");
    }

    #[test]
    fn unsupported_version_rejected() {
        let directory = TestDirectory::new();
        let path = directory.0.join("appearance.json");

        fs::write(&path, r#"{"version":999}"#).unwrap();

        assert!(Appearance::load(&path).is_err());
    }

    #[test]
    fn reduced_motion_uses_slower_refresh() {
        assert!(Motion::Reduced.frame_interval() > Motion::Balanced.frame_interval());

        assert!(Motion::Balanced.frame_interval() > Motion::Smooth.frame_interval());
    }
}
