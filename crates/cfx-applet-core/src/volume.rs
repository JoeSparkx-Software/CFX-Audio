// SPDX-License-Identifier: AGPL-3.0-or-later

use std::process::Command;
use thiserror::Error;

const DEFAULT_SINK: &str = "@DEFAULT_AUDIO_SINK@";

#[derive(Debug, Error)]
pub enum VolumeError {
    #[error("Unable to execute wpctl: {0}")]
    Io(#[from] std::io::Error),

    #[error("WirePlumber command failed: {0}")]
    Command(String),

    #[error("Invalid volume response")]
    InvalidResponse,

    #[error("Volume must be between 0 and 150 percent")]
    InvalidVolume,
}

/// Current system playback volume and mute state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VolumeState {
    pub percent: f32,
    pub muted: bool,
}

/// Desktop-independent system audio controls.
///
/// These controls operate on the system's default playback sink,
/// independently of the CFX DSP engine.
pub struct SystemVolume;

impl SystemVolume {
    pub const MAX_PERCENT: u8 = 150;

    pub fn read() -> Result<VolumeState, VolumeError> {
        let output = Self::run(&["get-volume", DEFAULT_SINK])?;
        Self::parse(&output)
    }

    pub fn set_percent(percent: u8) -> Result<(), VolumeError> {
        if percent > Self::MAX_PERCENT {
            return Err(VolumeError::InvalidVolume);
        }

        let value = format!("{percent}%");

        Self::run(&["set-volume", DEFAULT_SINK, &value])?;
        Ok(())
    }

    pub fn set_muted(muted: bool) -> Result<(), VolumeError> {
        let value = if muted { "1" } else { "0" };

        Self::run(&["set-mute", DEFAULT_SINK, value])?;
        Ok(())
    }

    fn run(args: &[&str]) -> Result<String, VolumeError> {
        let output = Command::new("wpctl")
            .args(args)
            .env("LC_ALL", "C")
            .output()?;

        if !output.status.success() {
            return Err(VolumeError::Command(
                String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            ));
        }

        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    fn parse(output: &str) -> Result<VolumeState, VolumeError> {
        let mut fields = output.split_whitespace();

        if fields.next() != Some("Volume:") {
            return Err(VolumeError::InvalidResponse);
        }

        let value = fields
            .next()
            .ok_or(VolumeError::InvalidResponse)?
            .parse::<f32>()
            .map_err(|_| VolumeError::InvalidResponse)?;

        let percent = value * 100.0;

        if !percent.is_finite() || percent < 0.0 {
            return Err(VolumeError::InvalidResponse);
        }

        Ok(VolumeState {
            percent,
            muted: fields.any(|field| field == "[MUTED]"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_normal_volume() {
        let state = SystemVolume::parse("Volume: 0.75").unwrap();

        assert_eq!(state.percent, 75.0);
        assert!(!state.muted);
    }

    #[test]
    fn reads_muted_volume() {
        let state = SystemVolume::parse("Volume: 0.50 [MUTED]").unwrap();

        assert_eq!(state.percent, 50.0);
        assert!(state.muted);
    }

    #[test]
    fn reads_zero_volume() {
        let state = SystemVolume::parse("Volume: 0.00").unwrap();

        assert_eq!(state.percent, 0.0);
        assert!(!state.muted);
    }

    #[test]
    fn reads_amplified_volume() {
        let state = SystemVolume::parse("Volume: 1.25").unwrap();

        assert_eq!(state.percent, 125.0);
    }

    #[test]
    fn rejects_invalid_responses() {
        for value in ["", "Invalid", "Volume: NaN", "Volume: inf", "Volume: -1.0"] {
            assert!(SystemVolume::parse(value).is_err());
        }
    }

    #[test]
    fn rejects_out_of_range_volume() {
        assert!(matches!(
            SystemVolume::set_percent(151),
            Err(VolumeError::InvalidVolume)
        ));
    }
}
