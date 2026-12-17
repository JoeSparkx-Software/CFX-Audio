// SPDX-License-Identifier: AGPL-3.0-or-later

pub const MIN_GAIN: f32 = -12.0;
pub const MAX_GAIN: f32 = 12.0;

pub const MIN_FREQUENCY: f32 = 20.0;
pub const MAX_FREQUENCY: f32 = 20_000.0;

pub fn frequency_to_position(frequency: f32) -> f32 {
    let frequency = frequency.clamp(MIN_FREQUENCY, MAX_FREQUENCY);

    (frequency / MIN_FREQUENCY).ln() / (MAX_FREQUENCY / MIN_FREQUENCY).ln()
}

#[allow(dead_code)]
pub fn position_to_frequency(position: f32) -> f32 {
    MIN_FREQUENCY * (MAX_FREQUENCY / MIN_FREQUENCY).powf(position.clamp(0.0, 1.0))
}

pub fn gain_to_position(gain: f32) -> f32 {
    let gain = gain.clamp(MIN_GAIN, MAX_GAIN);

    (MAX_GAIN - gain) / (MAX_GAIN - MIN_GAIN)
}

#[allow(dead_code)]
pub fn position_to_gain(position: f32) -> f32 {
    let position = position.clamp(0.0, 1.0);

    MAX_GAIN - position * (MAX_GAIN - MIN_GAIN)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frequency_boundaries() {
        assert_eq!(frequency_to_position(20.0), 0.0);

        assert!((frequency_to_position(20_000.0) - 1.0).abs() < 0.0001);
    }

    #[test]
    fn frequency_roundtrip() {
        for frequency in [20.0, 63.0, 125.0, 500.0, 1000.0, 8000.0, 20_000.0] {
            let position = frequency_to_position(frequency);

            let restored = position_to_frequency(position);

            assert!((restored - frequency).abs() < 0.05);
        }
    }

    #[test]
    fn gain_boundaries() {
        assert_eq!(gain_to_position(12.0), 0.0);
        assert_eq!(gain_to_position(0.0), 0.5);
        assert_eq!(gain_to_position(-12.0), 1.0);
    }

    #[test]
    fn gain_roundtrip() {
        for gain in [-12.0, -6.0, -3.0, 0.0, 3.0, 6.0, 12.0] {
            let restored = position_to_gain(gain_to_position(gain));

            assert!((restored - gain).abs() < 0.001);
        }
    }

    #[test]
    fn gain_clamping() {
        assert_eq!(position_to_gain(-1.0), 12.0);
        assert_eq!(position_to_gain(2.0), -12.0);
    }

    #[test]
    fn frequency_clamping() {
        assert_eq!(frequency_to_position(1.0), 0.0);
        assert_eq!(frequency_to_position(30_000.0), 1.0);
    }
}
