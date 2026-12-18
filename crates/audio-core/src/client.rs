// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::models::{AudioStatus, CommandResult, Effect, EqualizerResolution, Preset};

use crate::models::{DeviceList, Spectrum};

use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use std::{
    env,
    io::{Read, Write},
    os::unix::net::UnixStream,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use thiserror::Error;

const MAX_REQUEST: usize = 65_536;
const MAX_RESPONSE: usize = 262_144;

#[derive(Debug, Error)]
pub enum AudioError {
    #[error("Audio service: {0}")]
    Service(String),
    #[error("XDG_RUNTIME_DIR is unavailable")]
    RuntimeUnavailable,

    #[error("Audio engine is unavailable: {0}")]
    Connection(#[source] std::io::Error),

    #[error("Audio communication failed: {0}")]
    Io(#[from] std::io::Error),

    #[error("Invalid JSON response: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Engine rejected the command: {0}")]
    Engine(String),

    #[error("Invalid control response")]
    InvalidResponse,

    #[error("Control message exceeds maximum size")]
    MessageTooLarge,

    #[error("Control request timed out")]
    Timeout,

    #[error("Invalid setting: {0}")]
    InvalidSetting(String),
}

#[derive(Debug, Clone)]
pub struct AudioClient {
    socket_path: PathBuf,
    timeout: Duration,
}

impl AudioClient {
    pub fn new() -> Result<Self, AudioError> {
        let runtime = env::var_os("XDG_RUNTIME_DIR")
            .filter(|value| !value.is_empty())
            .ok_or(AudioError::RuntimeUnavailable)?;

        Ok(Self::with_socket(
            PathBuf::from(runtime)
                .join("cosmic-audio-fx")
                .join("control.sock"),
        ))
    }

    pub fn with_socket(path: impl Into<PathBuf>) -> Self {
        Self {
            socket_path: path.into(),
            timeout: Duration::from_secs(5),
        }
    }

    pub fn socket_path(&self) -> &Path {
        &self.socket_path
    }

    pub fn status(&self) -> Result<AudioStatus, AudioError> {
        self.request("status.get", json!({}))
    }

    pub fn spectrum(&self) -> Result<Spectrum, AudioError> {
        let spectrum: Spectrum = self.request("spectrum.get", json!({}))?;

        if !spectrum.is_valid() {
            return Err(AudioError::InvalidResponse);
        }

        Ok(spectrum)
    }

    pub fn devices(&self) -> Result<DeviceList, AudioError> {
        let mut list: DeviceList = self.request("device.list", json!({}))?;

        list.devices
            .sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));

        Ok(list)
    }

    pub fn set_device(&self, id: &str) -> Result<(), AudioError> {
        if id.is_empty() || id == "cosmic_audio_fx" {
            return Err(AudioError::InvalidSetting("Invalid output device".into()));
        }

        self.command("device.set", json!({"id": id}))
    }

    pub fn presets(&self) -> Result<Vec<Preset>, AudioError> {
        self.request("preset.list", json!({}))
    }

    pub fn set_auto_route(&self, enabled: bool) -> Result<(), AudioError> {
        self.command("routing.auto.set", json!({"enabled": enabled}))
    }

    pub fn set_power(&self, enabled: bool) -> Result<(), AudioError> {
        self.command(
            "power.set",
            json!({
                "enabled": enabled,
            }),
        )
    }

    pub fn create_preset(&self, name: &str) -> Result<(), AudioError> {
        self.command("preset.create", json!({"name": name}))
    }

    pub fn update_preset(&self, name: &str) -> Result<(), AudioError> {
        self.command("preset.update", json!({"name": name}))
    }

    pub fn rename_preset(&self, name: &str, new_name: &str) -> Result<(), AudioError> {
        self.command("preset.rename", json!({"name": name, "new_name": new_name}))
    }

    pub fn delete_preset(&self, name: &str) -> Result<(), AudioError> {
        self.command("preset.delete", json!({"name": name}))
    }

    pub fn set_preset(&self, name: &str) -> Result<(), AudioError> {
        if name.is_empty() {
            return Err(AudioError::InvalidSetting("Empty preset name".into()));
        }

        self.command(
            "preset.set",
            json!({
                "name": name,
            }),
        )
    }

    pub fn set_effect(&self, effect: Effect, value: f32) -> Result<(), AudioError> {
        self.set_effects(&[(effect, value)])
    }

    pub fn set_effects(&self, changes: &[(Effect, f32)]) -> Result<(), AudioError> {
        if changes.is_empty() {
            return Err(AudioError::InvalidSetting("Empty effect update".into()));
        }

        let mut effects = serde_json::Map::new();

        for &(effect, value) in changes {
            Self::validate(value, 0.0, 10.0)?;

            if effects.insert(effect.key().into(), json!(value)).is_some() {
                return Err(AudioError::InvalidSetting("Duplicate effect".into()));
            }
        }

        self.command(
            "effects.set",
            json!({
                "effects": effects,
            }),
        )
    }

    pub fn reset_equalizer(&self) -> Result<(), AudioError> {
        self.command("eq.reset", json!({}))
    }

    pub fn set_resolution(&self, resolution: EqualizerResolution) -> Result<(), AudioError> {
        self.command(
            "eq.count.set",
            json!({
                "count": resolution.count(),
            }),
        )
    }

    pub fn set_band_gains(&self, changes: &[(usize, f32)]) -> Result<(), AudioError> {
        self.set_bands("eq.gains.set", changes, -12.0, 12.0)
    }

    pub fn set_band_frequencies(&self, changes: &[(usize, f32)]) -> Result<(), AudioError> {
        self.set_bands("eq.frequencies.set", changes, 1.0, 24000.0)
    }

    pub fn set_balance(&self, value: f32) -> Result<(), AudioError> {
        self.set_scalar("eq.balance.set", value, -20.0, 20.0)
    }

    pub fn set_master_gain(&self, value: f32) -> Result<(), AudioError> {
        self.set_scalar("eq.master_gain.set", value, -20.0, 20.0)
    }

    pub fn set_filter_q(&self, value: f32) -> Result<(), AudioError> {
        self.set_scalar("eq.filter_q.set", value, 1.0, 3.0)
    }

    pub fn set_volume_leveling(&self, value: f32) -> Result<(), AudioError> {
        self.set_scalar("eq.volume_leveling.set", value, 0.0, 4.0)
    }

    fn set_bands(
        &self,
        method: &str,
        changes: &[(usize, f32)],
        minimum: f32,
        maximum: f32,
    ) -> Result<(), AudioError> {
        if changes.is_empty() {
            return Err(AudioError::InvalidSetting("Empty EQ update".into()));
        }

        let mut bands = serde_json::Map::new();

        for &(index, value) in changes {
            if index >= 31 {
                return Err(AudioError::InvalidSetting("Invalid EQ index".into()));
            }

            Self::validate(value, minimum, maximum)?;

            if bands.insert(index.to_string(), json!(value)).is_some() {
                return Err(AudioError::InvalidSetting("Duplicate EQ index".into()));
            }
        }

        self.command(
            method,
            json!({
                "bands": bands,
            }),
        )
    }

    fn set_scalar(
        &self,
        method: &str,
        value: f32,
        minimum: f32,
        maximum: f32,
    ) -> Result<(), AudioError> {
        Self::validate(value, minimum, maximum)?;
        self.command(method, json!({ "value": value }))
    }

    fn validate(value: f32, minimum: f32, maximum: f32) -> Result<(), AudioError> {
        if !value.is_finite() || value < minimum || value > maximum {
            return Err(AudioError::InvalidSetting(format!(
                "{value} outside {minimum}..{maximum}"
            )));
        }

        Ok(())
    }

    fn command(&self, method: &str, params: Value) -> Result<(), AudioError> {
        let result: CommandResult = self.request(method, params)?;

        if result.success {
            Ok(())
        } else {
            Err(AudioError::InvalidResponse)
        }
    }

    fn remaining(deadline: Instant) -> Result<Duration, AudioError> {
        let remaining = deadline.saturating_duration_since(Instant::now());

        if remaining.is_zero() {
            Err(AudioError::Timeout)
        } else {
            Ok(remaining)
        }
    }

    fn request<T: DeserializeOwned>(&self, method: &str, params: Value) -> Result<T, AudioError> {
        let request = json!({
            "id": 1,
            "method": method,
            "params": params,
        });

        let mut payload = serde_json::to_vec(&request)?;
        payload.push(b'\n');

        if payload.len() > MAX_REQUEST {
            return Err(AudioError::MessageTooLarge);
        }

        let deadline = Instant::now() + self.timeout;

        let mut stream = UnixStream::connect(&self.socket_path).map_err(AudioError::Connection)?;

        let mut offset = 0;

        while offset < payload.len() {
            stream.set_write_timeout(Some(Self::remaining(deadline)?))?;

            match stream.write(&payload[offset..]) {
                Ok(0) => return Err(AudioError::InvalidResponse),
                Ok(count) => offset += count,
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {
                    continue;
                }
                Err(error) => return Err(error.into()),
            }
        }

        let mut response = Vec::new();
        let mut buffer = [0u8; 4096];

        loop {
            stream.set_read_timeout(Some(Self::remaining(deadline)?))?;

            let count = match stream.read(&mut buffer) {
                Ok(count) => count,
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {
                    continue;
                }
                Err(error) => return Err(error.into()),
            };

            if count == 0 {
                return Err(AudioError::InvalidResponse);
            }

            response.extend_from_slice(&buffer[..count]);

            if response.len() > MAX_RESPONSE {
                return Err(AudioError::MessageTooLarge);
            }

            if let Some(index) = response.iter().position(|&byte| byte == b'\n') {
                response.truncate(index);
                break;
            }
        }

        let message: Value = serde_json::from_slice(&response)?;

        if message.get("id") != Some(&json!(1)) {
            return Err(AudioError::InvalidResponse);
        }

        if let Some(error) = message.get("error") {
            return Err(AudioError::Engine(
                error
                    .get("message")
                    .and_then(Value::as_str)
                    .unwrap_or("Unknown engine error")
                    .to_owned(),
            ));
        }

        let result = message.get("result").ok_or(AudioError::InvalidResponse)?;

        Ok(serde_json::from_value(result.clone())?)
    }
}
