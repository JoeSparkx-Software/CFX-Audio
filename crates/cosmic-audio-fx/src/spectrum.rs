// SPDX-License-Identifier: AGPL-3.0-or-later

use cosmic_audio_core::Spectrum;

use std::time::{Duration, Instant};

pub const BAND_COUNT: usize = Spectrum::BAND_COUNT;

pub struct SpectrumState {
    pub levels: [f32; BAND_COUNT],
    pub peaks: [f32; BAND_COUNT],

    target: [f32; BAND_COUNT],

    pub available: bool,
    pub busy: bool,

    pub last_request: Option<Instant>,

    last_response: Option<Instant>,
    last_frame: Instant,
}

impl Default for SpectrumState {
    fn default() -> Self {
        Self {
            levels: [0.0; BAND_COUNT],
            peaks: [0.0; BAND_COUNT],
            target: [0.0; BAND_COUNT],
            available: false,
            busy: false,
            last_request: None,
            last_response: None,
            last_frame: Instant::now(),
        }
    }
}

impl SpectrumState {
    pub fn receive(&mut self, spectrum: Spectrum) {
        self.target.copy_from_slice(&spectrum.bands);

        self.last_response = Some(Instant::now());
        self.available = true;
    }

    pub fn unavailable(&mut self) {
        self.target.fill(0.0);
        self.available = false;
        self.last_response = None;
    }

    pub fn clear(&mut self) {
        self.unavailable();

        self.levels.fill(0.0);
        self.peaks.fill(0.0);

        self.last_frame = Instant::now();
    }

    pub fn should_request(&self, now: Instant, interval: Duration) -> bool {
        !self.busy
            && self.last_request.is_none_or(|previous| {
                now.duration_since(previous)
                    >= if self.available {
                        interval
                    } else {
                        Duration::from_millis(250)
                    }
            })
    }

    pub fn animate(&mut self, now: Instant) {
        let elapsed = now.duration_since(self.last_frame).as_secs_f32().min(0.1);

        self.last_frame = now;

        // Do not keep displaying stale telemetry.
        if self
            .last_response
            .is_some_and(|previous| now.duration_since(previous) > Duration::from_millis(300))
        {
            self.unavailable();
        }

        for i in 0..BAND_COUNT {
            let target = self.target[i];

            // Quick attack, slower and smoother release.
            let time_constant = if target > self.levels[i] { 0.025 } else { 0.15 };

            let alpha = 1.0 - (-elapsed / time_constant).exp();

            self.levels[i] += (target - self.levels[i]) * alpha;

            if self.levels[i] < 0.001 {
                self.levels[i] = 0.0;
            }

            // Peak markers decay independently.
            self.peaks[i] = (self.peaks[i] - elapsed * 0.8).max(self.levels[i]);
        }
    }
}
