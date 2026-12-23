// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::{AudioClient, AudioError};

use std::{
    io::ErrorKind,
    process::Command,
    thread,
    time::{Duration, Instant},
};

pub struct EngineService;

impl EngineService {
    pub const UNIT: &'static str = "cfx-audio.service";

    pub fn start() -> Result<(), AudioError> {
        if let Some(image) = std::env::var_os("APPIMAGE") {
            let state = Command::new("systemctl")
                .args([
                    "--user",
                    "show",
                    "--property=LoadState",
                    "--value",
                    Self::UNIT,
                ])
                .output()
                .map_err(|error| AudioError::Service(error.to_string()))?;

            if String::from_utf8_lossy(&state.stdout).trim() == "not-found" {
                return Self::start_appimage(&image);
            }
        }

        let output = Command::new("systemctl")
            .args(["--user", "--no-block", "start", Self::UNIT])
            .output()
            .map_err(|error| AudioError::Service(error.to_string()))?;

        if !output.status.success() {
            let message = String::from_utf8_lossy(&output.stderr);

            return Err(AudioError::Service(message.trim().to_owned()));
        }

        Ok(())
    }

    fn start_appimage(image: &std::ffi::OsStr) -> Result<(), AudioError> {
        let output = Command::new("systemd-run")
            .args([
                "--user",
                "--collect",
                "--unit=cfx-audio.service",
                "--service-type=exec",
                "--property=Restart=on-failure",
                "--property=RestartSec=2s",
                "--property=StartLimitIntervalSec=180",
                "--property=StartLimitBurst=5",
                "--property=RestartPreventExitStatus=6",
                "--property=KillSignal=SIGTERM",
                "--property=TimeoutStopSec=20s",
                "--property=UMask=0077",
                "--property=Wants=pipewire.service wireplumber.service",
                "--property=After=pipewire.service wireplumber.service",
                "--",
            ])
            .arg(image)
            .arg("--engine")
            .output()
            .map_err(|error| AudioError::Service(error.to_string()))?;

        if output.status.success() {
            Ok(())
        } else {
            Err(AudioError::Service(
                String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            ))
        }
    }

    pub fn stop(client: &AudioClient) -> Result<(), AudioError> {
        let output = Command::new("systemctl")
            .args(["--user", "stop", Self::UNIT])
            .output()
            .map_err(|error| AudioError::Service(error.to_string()))?;

        if !output.status.success() {
            return Err(AudioError::Service(
                String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            ));
        }

        match client.status() {
            Err(error) if Self::engine_missing(&error) => Ok(()),
            Ok(_) => Err(AudioError::Service(
                "An audio engine is still running outside the service".into(),
            )),
            Err(error) => Err(error),
        }
    }

    pub fn restart(client: &AudioClient) -> Result<(), AudioError> {
        Self::stop(client)?;
        Self::ensure_running(client)
    }

    pub fn start_at_login() -> Result<bool, AudioError> {
        if std::env::var_os("APPIMAGE").is_some() {
            return Ok(false);
        }

        let output = Command::new("systemctl")
            .args(["--user", "is-enabled", Self::UNIT])
            .output()
            .map_err(|error| AudioError::Service(error.to_string()))?;

        let state = String::from_utf8_lossy(&output.stdout);

        match state.trim() {
            "enabled" => Ok(true),
            "disabled" | "enabled-runtime" => Ok(false),
            _ => {
                let message = String::from_utf8_lossy(&output.stderr);

                Err(AudioError::Service(format!(
                    "Cannot determine startup preference: {} {}",
                    state.trim(),
                    message.trim(),
                )))
            }
        }
    }

    pub fn set_start_at_login(enabled: bool) -> Result<bool, AudioError> {
        if std::env::var_os("APPIMAGE").is_some() {
            return Err(AudioError::Service(
                "Automatic startup is not supported in portable mode".into(),
            ));
        }

        let action = if enabled { "enable" } else { "disable" };

        let output = Command::new("systemctl")
            .args(["--user", action, Self::UNIT])
            .output()
            .map_err(|error| AudioError::Service(error.to_string()))?;

        if !output.status.success() {
            return Err(AudioError::Service(
                String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            ));
        }

        Self::start_at_login()
    }

    fn engine_missing(error: &AudioError) -> bool {
        matches!(
            error,
            AudioError::Connection(error)
                if matches!(
                    error.kind(),
                    ErrorKind::NotFound | ErrorKind::ConnectionRefused
                )
        )
    }

    pub fn ensure_running(client: &AudioClient) -> Result<(), AudioError> {
        match client.status() {
            Ok(_) => return Ok(()),
            Err(error) if Self::engine_missing(&error) => {}
            Err(error) => return Err(error),
        }

        Self::start()?;

        let deadline = Instant::now() + Duration::from_secs(15);

        loop {
            match client.status() {
                Ok(_) => return Ok(()),
                Err(error) if Self::engine_missing(&error) => {}
                Err(error) => return Err(error),
            }

            if Instant::now() >= deadline {
                return Err(AudioError::Service(
                    "Audio engine did not become ready".into(),
                ));
            }

            thread::sleep(Duration::from_millis(250));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_socket_allows_startup() {
        let error = AudioError::Connection(ErrorKind::NotFound.into());
        assert!(EngineService::engine_missing(&error));
    }

    #[test]
    fn refused_connection_allows_startup() {
        let error = AudioError::Connection(ErrorKind::ConnectionRefused.into());
        assert!(EngineService::engine_missing(&error));
    }

    #[test]
    fn permission_failure_does_not_start_engine() {
        let error = AudioError::Connection(ErrorKind::PermissionDenied.into());
        assert!(!EngineService::engine_missing(&error));
    }

    #[test]
    fn request_timeout_does_not_start_engine() {
        assert!(!EngineService::engine_missing(&AudioError::Timeout));
    }
}
