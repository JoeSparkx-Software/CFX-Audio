// SPDX-License-Identifier: AGPL-3.0-or-later

use cosmic_audio_core::{AudioClient, AudioError, Effect, EqualizerResolution};

fn near(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() < 0.15
}

fn run() -> Result<(), AudioError> {
    let client = AudioClient::new()?;

    println!("Cosmic Audio FX — Rust live integration test\n");

    client.set_power(true)?;
    assert!(client.status()?.power);
    println!("[PASS] Enable enhancement");

    client.set_preset("Music")?;
    assert_eq!(client.status()?.preset.as_deref(), Some("Music"));
    println!("[PASS] Select preset");

    client.set_effects(&[(Effect::Bass, 7.5), (Effect::Fidelity, 5.0)])?;

    let status = client.status()?;

    assert!(near(status.effects.bass, 7.5));
    assert!(near(status.effects.fidelity, 5.0));
    assert!(status.modified);

    println!("[PASS] Multiple effect updates");

    for resolution in EqualizerResolution::ALL {
        client.set_resolution(resolution)?;

        let status = client.status()?;

        assert_eq!(status.equalizer.num_bands, resolution.count());

        assert_eq!(status.equalizer.bands.len(), resolution.count());

        println!("[PASS] {}-band equalizer", resolution.count());
    }

    client.set_resolution(EqualizerResolution::Ten)?;

    client.set_band_gains(&[(0, 3.0), (1, -2.0)])?;

    let status = client.status()?;

    assert!(near(status.equalizer.bands[0].gain, 3.0));
    assert!(near(status.equalizer.bands[1].gain, -2.0));

    println!("[PASS] Equalizer gain updates");

    client.set_band_frequencies(&[(0, 75.0), (1, 125.0)])?;

    let status = client.status()?;

    assert!(near(status.equalizer.bands[0].frequency, 75.0));

    assert!(near(status.equalizer.bands[1].frequency, 125.0));

    println!("[PASS] Equalizer frequency updates");

    client.set_balance(-5.0)?;
    client.set_master_gain(-3.0)?;
    client.set_filter_q(1.5)?;
    client.set_volume_leveling(2.0)?;

    let eq = client.status()?.equalizer;

    assert!(near(eq.balance, -5.0));
    assert!(near(eq.master_gain, -3.0));
    assert!(near(eq.filter_q, 1.5));
    assert!(near(eq.volume_leveling, 2.0));

    println!("[PASS] Advanced audio controls");

    client.set_power(false)?;
    assert!(!client.status()?.power);

    client.set_power(true)?;
    assert!(client.status()?.power);

    println!("[PASS] Enhancement bypass");

    assert!(matches!(
        client.set_effect(Effect::Bass, 99.0),
        Err(AudioError::InvalidSetting(_))
    ));

    assert!(matches!(
        client.set_effect(Effect::Bass, f32::NAN),
        Err(AudioError::InvalidSetting(_))
    ));

    assert!(matches!(
        client.set_band_gains(&[(31, 3.0)]),
        Err(AudioError::InvalidSetting(_))
    ));

    println!("[PASS] Client-side validation");

    assert!(matches!(
        client.set_preset("Invalid Preset"),
        Err(AudioError::Engine(_))
    ));

    println!("[PASS] Server-side error handling");

    let presets = client.presets()?;

    assert_eq!(presets.len(), 12);

    println!("[PASS] Factory preset catalogue");

    // Return to a known listening configuration.
    client.set_preset("Music")?;
    client.set_resolution(EqualizerResolution::Ten)?;
    client.set_balance(0.0)?;
    client.set_master_gain(0.0)?;
    client.set_filter_q(1.0)?;
    client.set_volume_leveling(0.0)?;
    client.set_preset("Music")?;

    println!("\nAll Rust live integration checks passed.");

    Ok(())
}

fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("[FAIL] {error}");
            std::process::ExitCode::FAILURE
        }
    }
}
