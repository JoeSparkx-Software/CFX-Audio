// SPDX-License-Identifier: AGPL-3.0-or-later

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Preset {
    pub name: String,
    pub factory: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Effects {
    pub fidelity: f32,
    pub ambience: f32,
    pub surround: f32,
    pub dynamicboost: f32,
    pub bass: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Effect {
    Fidelity,
    Ambience,
    Surround,
    DynamicBoost,
    Bass,
}

impl Effect {
    pub const ALL: [Self; 5] = [
        Self::Fidelity,
        Self::Ambience,
        Self::Surround,
        Self::DynamicBoost,
        Self::Bass,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::Fidelity => "fidelity",
            Self::Ambience => "ambience",
            Self::Surround => "surround",
            Self::DynamicBoost => "dynamicboost",
            Self::Bass => "bass",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Fidelity => "Clarity",
            Self::Ambience => "Ambience",
            Self::Surround => "Surround",
            Self::DynamicBoost => "Dynamic Boost",
            Self::Bass => "Bass Boost",
        }
    }
}

impl Effects {
    pub fn get(&self, effect: Effect) -> f32 {
        match effect {
            Effect::Fidelity => self.fidelity,
            Effect::Ambience => self.ambience,
            Effect::Surround => self.surround,
            Effect::DynamicBoost => self.dynamicboost,
            Effect::Bass => self.bass,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EqualizerBand {
    pub index: usize,
    pub frequency: f32,
    pub gain: f32,
    pub min_frequency: f32,
    pub max_frequency: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Equalizer {
    pub num_bands: usize,
    pub bands: Vec<EqualizerBand>,
    pub balance: f32,
    pub master_gain: f32,
    pub filter_q: f32,
    pub volume_leveling: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EqualizerResolution {
    Five,
    Ten,
    Fifteen,
    Twenty,
    ThirtyOne,
}

impl EqualizerResolution {
    pub const ALL: [Self; 5] = [
        Self::Five,
        Self::Ten,
        Self::Fifteen,
        Self::Twenty,
        Self::ThirtyOne,
    ];

    pub fn count(self) -> usize {
        match self {
            Self::Five => 5,
            Self::Ten => 10,
            Self::Fifteen => 15,
            Self::Twenty => 20,
            Self::ThirtyOne => 31,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioStatus {
    #[serde(default)]
    pub auto_route: bool,
    pub running: bool,
    pub power: bool,
    pub muted: bool,
    pub preset: Option<String>,
    pub modified: bool,
    pub effects: Effects,
    pub equalizer: Equalizer,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CommandResult {
    pub success: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Spectrum {
    pub sample_rate: u32,
    pub fft_size: usize,
    pub band_count: usize,
    pub min_frequency: f32,
    pub max_frequency: f32,
    pub bands: Vec<f32>,
}

impl Spectrum {
    pub const BAND_COUNT: usize = 128;

    pub fn is_valid(&self) -> bool {
        self.sample_rate == 48000
            && self.fft_size == 4096
            && self.band_count == Self::BAND_COUNT
            && self.bands.len() == Self::BAND_COUNT
            && self.min_frequency == 20.0
            && self.max_frequency == 20000.0
            && self
                .bands
                .iter()
                .all(|value| value.is_finite() && (0.0..=1.0).contains(value))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioDevice {
    pub id: String,
    pub name: String,
    pub is_default: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceList {
    #[serde(default)]
    pub system_output: Option<String>,
    pub selected: Option<String>,
    pub devices: Vec<AudioDevice>,
}
