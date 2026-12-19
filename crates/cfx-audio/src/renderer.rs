// SPDX-License-Identifier: AGPL-3.0-or-later

use std::env;
use std::ffi::OsStr;
use std::fs;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::Command;

/// Use software OpenGL on systems whose DRM cards all use the legacy
/// radeon driver. Hardware OpenGL also showed corruption on the Mint test laptop.
/// Leave unknown, mixed and newer GPU configurations alone.
fn uses_only_legacy_radeon(drm: &Path) -> bool {
    let Ok(entries) = fs::read_dir(drm) else {
        return false;
    };

    let mut found_card = false;
    for entry in entries {
        let Ok(entry) = entry else {
            return false;
        };
        let name = entry.file_name();
        let Some(index) = name.to_str().and_then(|name| name.strip_prefix("card")) else {
            continue;
        };
        if index.is_empty() || !index.bytes().all(|byte| byte.is_ascii_digit()) {
            continue;
        }

        let Ok(driver) = fs::read_link(entry.path().join("device/driver")) else {
            return false;
        };
        if driver.file_name() != Some(OsStr::new("radeon")) {
            return false;
        }
        found_card = true;
    }

    found_card
}

fn should_prefer_gl(explicit_backend: bool, drm: &Path) -> bool {
    !explicit_backend && uses_only_legacy_radeon(drm)
}

fn set_gl_environment(command: &mut Command, explicit_software: bool) {
    command.env("WGPU_BACKEND", "gl");
    if !explicit_software {
        command.env("LIBGL_ALWAYS_SOFTWARE", "1");
    }
}

/// Run before libcosmic initializes its renderer. Re-exec with a child
/// environment instead of mutating the process environment (unsafe in Rust
/// 2024). The explicit override prevents a second re-exec.
pub fn configure_backend() {
    if !should_prefer_gl(
        env::var_os("WGPU_BACKEND").is_some(),
        Path::new("/sys/class/drm"),
    ) {
        return;
    }

    let executable = match env::current_exe() {
        Ok(executable) => executable,
        Err(error) => {
            eprintln!("CFX Audio: unable to resolve executable for OpenGL: {error}");
            return;
        }
    };

    let explicit_software = env::var_os("LIBGL_ALWAYS_SOFTWARE").is_some();
    let mut command = Command::new(executable);
    command.args(env::args_os().skip(1));
    set_gl_environment(&mut command, explicit_software);
    if explicit_software {
        eprintln!(
            "CFX Audio: legacy Radeon driver detected; selecting OpenGL with user software-rendering setting"
        );
    } else {
        eprintln!("CFX Audio: legacy Radeon driver detected; selecting software OpenGL");
    }
    let error = command.exec();
    eprintln!("CFX Audio: OpenGL re-launch failed: {error}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    fn card(drm: &Path, name: &str, driver: &str) {
        let device = drm.join(name).join("device");
        fs::create_dir_all(&device).unwrap();
        symlink(
            Path::new("/sys/bus/pci/drivers").join(driver),
            device.join("driver"),
        )
        .unwrap();
    }

    #[test]
    fn legacy_radeon_prefers_gl() {
        let drm = tempfile::tempdir().unwrap();
        card(drm.path(), "card0", "radeon");
        fs::create_dir(drm.path().join("card0-HDMI-A-1")).unwrap();
        assert!(should_prefer_gl(false, drm.path()));
    }

    #[test]
    fn explicit_backend_is_preserved() {
        let drm = tempfile::tempdir().unwrap();
        card(drm.path(), "card0", "radeon");
        assert!(!should_prefer_gl(true, drm.path()));
    }

    #[test]
    fn automatic_gl_uses_software_rendering() {
        let mut command = Command::new("cfx-audio");
        set_gl_environment(&mut command, false);
        let backend = command.get_envs().find(|(key, _)| *key == "WGPU_BACKEND");
        let software = command
            .get_envs()
            .find(|(key, _)| *key == "LIBGL_ALWAYS_SOFTWARE");
        assert_eq!(backend.unwrap().1, Some(OsStr::new("gl")));
        assert_eq!(software.unwrap().1, Some(OsStr::new("1")));
    }

    #[test]
    fn explicit_software_setting_is_preserved() {
        let mut command = Command::new("cfx-audio");
        set_gl_environment(&mut command, true);
        let software = command
            .get_envs()
            .find(|(key, _)| *key == "LIBGL_ALWAYS_SOFTWARE");
        assert!(software.is_none());
    }

    #[test]
    fn newer_and_mixed_drivers_keep_default() {
        let drm = tempfile::tempdir().unwrap();
        card(drm.path(), "card0", "amdgpu");
        assert!(!should_prefer_gl(false, drm.path()));
        card(drm.path(), "card1", "radeon");
        assert!(!should_prefer_gl(false, drm.path()));
    }

    #[test]
    fn missing_or_unknown_device_keeps_default() {
        let drm = tempfile::tempdir().unwrap();
        assert!(!should_prefer_gl(false, drm.path()));
        assert!(!should_prefer_gl(false, &drm.path().join("missing")));
        fs::create_dir(drm.path().join("card0")).unwrap();
        assert!(!should_prefer_gl(false, drm.path()));
    }

    #[test]
    fn multiple_legacy_cards_prefer_gl() {
        let drm = tempfile::tempdir().unwrap();
        card(drm.path(), "card0", "radeon");
        card(drm.path(), "card1", "radeon");
        assert!(should_prefer_gl(false, drm.path()));
    }
}
