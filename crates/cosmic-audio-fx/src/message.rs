// SPDX-License-Identifier: AGPL-3.0-or-later

use cosmic_audio_core::{AudioStatus, Effect, Preset};

#[derive(Debug, Clone)]
pub struct Snapshot {
    pub status: AudioStatus,
    pub presets: Vec<Preset>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Refresh,
    SetPower(bool),
    SelectPreset(String),
    EffectChanged(Effect, f32),
    ApplyEffects,
    Loaded(Result<Snapshot, String>),
}
