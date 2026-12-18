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
    pub const UNIT: &'static str = "cosmic-audio-fx.service";

    pub fn start() -> Result<(), AudioError> {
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
