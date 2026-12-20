// SPDX-License-Identifier: AGPL-3.0-or-later

use cfx_audio_core::{AudioClient, AudioError, AudioStatus, DeviceList, Preset};

/// Desktop-independent state required by a CFX Audio applet.
#[derive(Debug, Clone, PartialEq)]
pub struct AppletSnapshot {
    pub status: AudioStatus,
    pub devices: DeviceList,
    pub presets: Vec<Preset>,
}

/// Actions supported by desktop applet integrations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppletAction {
    SetPower(bool),
    SelectDevice(String),
    SelectPreset(String),
}

/// Shared controller for desktop applet implementations.
///
/// This controller communicates with the existing audio engine.
/// It does not own or automatically start the engine.
#[derive(Debug, Clone)]
pub struct AppletController {
    client: AudioClient,
}

impl AppletController {
    pub fn new() -> Result<Self, AudioError> {
        Ok(Self::with_client(AudioClient::new()?))
    }

    pub fn with_client(client: AudioClient) -> Self {
        Self { client }
    }

    pub fn status(&self) -> Result<AudioStatus, AudioError> {
        self.client.status()
    }

    /// Fetch the current state for the applet popup.
    pub fn snapshot(&self) -> Result<AppletSnapshot, AudioError> {
        Ok(AppletSnapshot {
            status: self.client.status()?,
            devices: self.client.devices()?,
            presets: self.client.presets()?,
        })
    }

    /// Apply an action through the existing engine IPC client.
    pub fn execute(&self, action: AppletAction) -> Result<(), AudioError> {
        match action {
            AppletAction::SetPower(enabled) => self.client.set_power(enabled),

            AppletAction::SelectDevice(id) => self.client.set_device(&id),

            AppletAction::SelectPreset(name) => self.client.set_preset(&name),
        }
    }
}

pub mod volume;
pub use volume::{SystemVolume, VolumeError, VolumeState};

pub mod registry;
