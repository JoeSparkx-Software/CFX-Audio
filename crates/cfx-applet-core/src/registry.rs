// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

pub const COSMIC_APPLET_ID: &str = "io.github.JoeSparkx_Software.CFXAudio.Applet";

pub const COSMIC_APPLET_NAME: &str = "CFX Audio - Cosmic / Wayland";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppletProvider {
    pub id: String,
    pub name: String,
    pub desktop: String,
    pub session: String,
    pub installed: bool,
}

impl AppletProvider {
    pub fn is_native_cosmic(&self) -> bool {
        self.id == COSMIC_APPLET_ID
    }

    pub fn compatible(&self, desktop: &str, session: &str) -> bool {
        matches_environment(&self.desktop, desktop) && matches_environment(&self.session, session)
    }
}

fn matches_environment(required: &str, current: &str) -> bool {
    required.split(';').map(str::trim).any(|required| {
        !required.is_empty()
            && (required == "*"
                || current
                    .split(':')
                    .any(|current| required.eq_ignore_ascii_case(current.trim())))
    })
}

fn data_directories() -> Vec<PathBuf> {
    let mut directories = Vec::new();

    if let Some(home) =
        std::env::var_os("XDG_DATA_HOME").filter(|path| PathBuf::from(path).is_absolute())
    {
        directories.push(PathBuf::from(home));
    } else if let Some(home) = std::env::var_os("HOME") {
        directories.push(PathBuf::from(home).join(".local/share"));
    }

    let system = std::env::var_os("XDG_DATA_DIRS")
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "/usr/local/share:/usr/share".into());

    directories.extend(std::env::split_paths(&system).filter(|path| path.is_absolute()));

    directories
}

fn parse_provider(id: &str, contents: &str) -> Option<AppletProvider> {
    let mut fields = HashMap::new();
    let mut active = false;

    for line in contents.lines().map(str::trim) {
        if line.starts_with('[') {
            if active {
                break;
            }

            active = line == "[Desktop Entry]";
        } else if active
            && !line.starts_with('#')
            && let Some((key, value)) = line.split_once('=')
        {
            fields.insert(key.trim(), value.trim());
        }
    }

    if fields.get("X-CFX-Audio-Applet") != Some(&"true")
        || fields.get("Type") != Some(&"Application")
        || fields.get("Hidden") == Some(&"true")
    {
        return None;
    }

    let name = *fields.get("Name")?;
    let desktop = *fields.get("X-CFX-Audio-Desktop")?;
    let session = *fields.get("X-CFX-Audio-Session")?;

    if name.is_empty() || desktop.is_empty() || session.is_empty() {
        return None;
    }

    Some(AppletProvider {
        id: id.into(),
        name: name.into(),
        desktop: desktop.into(),
        session: session.into(),
        installed: true,
    })
}

/// Discover registered providers without executing their commands.
///
/// COSMIC is the bundled provider. Other providers must explicitly
/// identify themselves using CFX Audio desktop-entry metadata.
pub fn discover(cosmic_installed: bool, portable: bool) -> Vec<AppletProvider> {
    let mut providers = Vec::new();
    let mut seen = HashSet::new();

    seen.insert(COSMIC_APPLET_ID.to_owned());

    if !portable || cosmic_installed {
        providers.push(AppletProvider {
            id: COSMIC_APPLET_ID.into(),
            name: COSMIC_APPLET_NAME.into(),
            desktop: "COSMIC".into(),
            session: "wayland".into(),
            installed: cosmic_installed,
        });
    }

    let mut community = Vec::new();

    for directory in data_directories() {
        let Ok(entries) = std::fs::read_dir(directory.join("applications")) else {
            continue;
        };

        for entry in entries.flatten() {
            let path = entry.path();

            if path.extension().and_then(|ext| ext.to_str()) != Some("desktop") {
                continue;
            }

            let Some(id) = path.file_stem().and_then(|id| id.to_str()) else {
                continue;
            };

            if !seen.insert(id.to_owned()) {
                continue;
            }

            if !std::fs::metadata(&path).is_ok_and(|meta| meta.is_file() && meta.len() <= 65536) {
                continue;
            }

            if let Ok(contents) = std::fs::read_to_string(&path)
                && let Some(provider) = parse_provider(id, &contents)
            {
                community.push(provider);
            }
        }
    }

    community.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));

    providers.extend(community);
    providers
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROVIDER: &str = "\
[Desktop Entry]
Type=Application
Name=CFX Audio - Ubuntu / GNOME
X-CFX-Audio-Applet=true
X-CFX-Audio-Desktop=GNOME;ubuntu
X-CFX-Audio-Session=wayland;x11
";

    #[test]
    fn discovers_registered_provider() {
        let provider = parse_provider("test.gnome", PROVIDER).unwrap();

        assert_eq!(provider.name, "CFX Audio - Ubuntu / GNOME");
        assert!(provider.compatible("ubuntu:GNOME", "wayland"));
        assert!(provider.compatible("GNOME", "x11"));
        assert!(!provider.compatible("COSMIC", "wayland"));
        assert!(!provider.is_native_cosmic());
    }

    #[test]
    fn ignores_unregistered_applications() {
        assert!(
            parse_provider(
                "unrelated.application",
                "[Desktop Entry]\nType=Application\nName=Other"
            )
            .is_none()
        );
    }

    #[test]
    fn ignores_hidden_providers() {
        let contents = format!("{PROVIDER}Hidden=true\n");

        assert!(parse_provider("test.gnome", &contents).is_none());
    }

    #[test]
    fn rejects_incompatible_sessions() {
        assert!(matches_environment("wayland", "WAYLAND"));
        assert!(!matches_environment("wayland", "x11"));
        assert!(matches_environment("wayland;x11", "x11"));
    }

    #[test]
    fn exposes_bundled_cosmic_provider() {
        let providers = discover(true, false);
        let cosmic = &providers[0];

        assert_eq!(cosmic.name, COSMIC_APPLET_NAME);
        assert!(cosmic.is_native_cosmic());
        assert!(cosmic.compatible("COSMIC", "wayland"));
        assert!(!cosmic.compatible("COSMIC", "x11"));
    }
}
