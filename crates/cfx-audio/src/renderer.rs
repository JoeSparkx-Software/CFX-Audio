// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::appearance::Appearance;
use serde::{Deserialize, Serialize};
use std::env;
use std::os::unix::process::CommandExt;
use std::process::Command;

const NOTICE: &str = "CFX_AUTO_X11_SOFTWARE";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RendererMode {
    #[default]
    Automatic,
    Vulkan,
    OpenGl,
    SoftwareOpenGl,
}

impl RendererMode {
    pub const ALL: [Self; 4] = [
        Self::Automatic,
        Self::Vulkan,
        Self::OpenGl,
        Self::SoftwareOpenGl,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Automatic => "Automatic (recommended)",
            Self::Vulkan => "Vulkan",
            Self::OpenGl => "OpenGL",
            Self::SoftwareOpenGl => "Software OpenGL",
        }
    }
}

fn is_x11() -> bool {
    env::var("XDG_SESSION_TYPE").is_ok_and(|session| session.eq_ignore_ascii_case("x11"))
}

fn select_backend(
    preference: RendererMode,
    x11: bool,
    explicit_backend: bool,
) -> Option<RendererMode> {
    if explicit_backend {
        return None;
    }

    match preference {
        RendererMode::Automatic if x11 => Some(RendererMode::SoftwareOpenGl),
        RendererMode::Automatic => None,
        mode => Some(mode),
    }
}

pub fn compatibility_notice() -> bool {
    is_x11()
        && env::var(NOTICE).is_ok_and(|value| value == "1")
        && env::var("WGPU_BACKEND").is_ok_and(|value| value == "gl")
        && env::var("LIBGL_ALWAYS_SOFTWARE").is_ok_and(|value| value == "1")
}

pub fn configure_backend() {
    let preference = Appearance::path()
        .and_then(|path| Appearance::load(&path))
        .unwrap_or_default()
        .renderer;

    let x11 = is_x11();

    let Some(mode) = select_backend(preference, x11, env::var_os("WGPU_BACKEND").is_some()) else {
        return;
    };

    let executable = match env::current_exe() {
        Ok(executable) => executable,
        Err(error) => {
            eprintln!("CFX Audio: unable to resolve executable: {error}");
            return;
        }
    };

    let explicit_software = env::var_os("LIBGL_ALWAYS_SOFTWARE").is_some();

    let mut command = Command::new(executable);

    command.args(env::args_os().skip(1));
    command.env_remove(NOTICE);

    match mode {
        RendererMode::Vulkan => {
            command.env("WGPU_BACKEND", "vulkan");
        }

        RendererMode::OpenGl => {
            command.env("WGPU_BACKEND", "gl");
        }

        RendererMode::SoftwareOpenGl => {
            command.env("WGPU_BACKEND", "gl");

            if !explicit_software {
                command.env("LIBGL_ALWAYS_SOFTWARE", "1");

                if x11 && preference == RendererMode::Automatic {
                    command.env(NOTICE, "1");

                    eprintln!("CFX Audio: X11 detected; selecting software OpenGL");
                }
            }
        }

        RendererMode::Automatic => return,
    }

    let error = command.exec();

    eprintln!("CFX Audio: renderer re-launch failed: {error}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn automatic_x11_uses_software_opengl() {
        assert_eq!(
            select_backend(RendererMode::Automatic, true, false),
            Some(RendererMode::SoftwareOpenGl)
        );
    }

    #[test]
    fn automatic_wayland_keeps_default() {
        assert_eq!(select_backend(RendererMode::Automatic, false, false), None);
    }

    #[test]
    fn manual_vulkan_overrides_x11_default() {
        assert_eq!(
            select_backend(RendererMode::Vulkan, true, false),
            Some(RendererMode::Vulkan)
        );
    }

    #[test]
    fn manual_opengl_overrides_x11_default() {
        assert_eq!(
            select_backend(RendererMode::OpenGl, true, false),
            Some(RendererMode::OpenGl)
        );
    }

    #[test]
    fn software_opengl_can_be_selected_on_wayland() {
        assert_eq!(
            select_backend(RendererMode::SoftwareOpenGl, false, false),
            Some(RendererMode::SoftwareOpenGl)
        );
    }

    #[test]
    fn explicit_environment_override_is_preserved() {
        for mode in RendererMode::ALL {
            assert_eq!(select_backend(mode, true, true), None);
        }
    }
}
