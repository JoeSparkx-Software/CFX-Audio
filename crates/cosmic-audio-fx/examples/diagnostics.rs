// SPDX-License-Identifier: AGPL-3.0-or-later

use cosmic_audio_core::{AudioClient, AudioError, Effect};

fn run() -> Result<(), AudioError> {
    let client = AudioClient::new()?;

    println!("Cosmic Audio FX {}", env!("CARGO_PKG_VERSION"));
    println!("Rust application prototype");
    println!();

    let status = client.status()?;
    let presets = client.presets()?;

    println!("Engine running: {}", status.running);
    println!("Enhancement: {}", status.power);
    println!("Muted: {}", status.muted);

    println!("Preset: {}", status.preset.as_deref().unwrap_or("Custom"));

    println!("Modified: {}", status.modified);

    println!("\nEffects:");

    for effect in Effect::ALL {
        println!("  {:<16} {:.1}", effect.label(), status.effects.get(effect),);
    }

    println!("\nEqualizer: {} bands", status.equalizer.num_bands);

    for band in &status.equalizer.bands {
        println!(
            "  {:>2}: {:>8.1} Hz  {:+5.1} dB",
            band.index, band.frequency, band.gain,
        );
    }

    println!("\nAvailable presets: {}", presets.len());

    for preset in presets {
        println!("  {}", preset.name);
    }

    Ok(())
}

fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Cosmic Audio FX: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}
