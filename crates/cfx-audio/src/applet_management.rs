// SPDX-License-Identifier: AGPL-3.0-or-later

use cosmic::cosmic_config::{Config, ConfigGet, ConfigSet};

use cfx_applet_core::registry::{self, AppletProvider};

pub use registry::COSMIC_APPLET_ID as APPLET_ID;

const PANEL_ID: &str = "com.system76.CosmicPanel";
const CONFIG_VERSION: u64 = 1;

type Wings = Option<(Vec<String>, Vec<String>)>;
type Center = Option<Vec<String>>;

#[derive(Debug, Clone)]
pub enum AppletOperation {
    Refresh,
    Start(String),
    Stop,
}

#[derive(Debug, Clone)]
pub struct AppletState {
    pub providers: Vec<AppletProvider>,
    pub desktop: String,
    pub session: String,
    pub compatible: bool,
    pub installed: bool,
    pub portable: bool,
    pub panels: Vec<String>,
    pub registered: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PanelPlugins {
    wings: Wings,
    center: Center,
}

impl PanelPlugins {
    fn contains(&self) -> bool {
        self.wings
            .as_ref()
            .is_some_and(|(left, right)| left.iter().chain(right).any(|id| id == APPLET_ID))
            || self
                .center
                .as_ref()
                .is_some_and(|center| center.iter().any(|id| id == APPLET_ID))
    }

    fn insert(&mut self) -> Result<(), String> {
        if self.contains() {
            return Ok(());
        }

        if let Some((_, right)) = &mut self.wings {
            right.push(APPLET_ID.to_owned());
        } else if let Some(center) = &mut self.center {
            center.push(APPLET_ID.to_owned());
        } else {
            return Err("Panel has no available applet area".into());
        }

        Ok(())
    }

    fn remove(&mut self) {
        if let Some((left, right)) = &mut self.wings {
            left.retain(|id| id != APPLET_ID);
            right.retain(|id| id != APPLET_ID);
        }

        if let Some(center) = &mut self.center {
            center.retain(|id| id != APPLET_ID);
        }
    }
}

struct Panel {
    name: String,
    config: Config,
    plugins: PanelPlugins,
}

impl Panel {
    fn load(name: String) -> Result<Self, String> {
        let config = Config::new(&format!("{PANEL_ID}.{name}"), CONFIG_VERSION)
            .map_err(|error| error.to_string())?;

        let wings = config
            .get::<Wings>("plugins_wings")
            .map_err(|error| error.to_string())?;

        let center = config
            .get::<Center>("plugins_center")
            .map_err(|error| error.to_string())?;

        Ok(Self {
            name,
            config,
            plugins: PanelPlugins { wings, center },
        })
    }

    fn apply(&self, updated: &PanelPlugins) -> Result<(), String> {
        if updated.wings != self.plugins.wings {
            self.config
                .set("plugins_wings", &updated.wings)
                .map_err(|error| error.to_string())?;
        }

        if updated.center != self.plugins.center {
            self.config
                .set("plugins_center", &updated.center)
                .map_err(|error| error.to_string())?;
        }

        Ok(())
    }
}

fn installed() -> bool {
    std::env::var_os("PATH").is_some_and(|path| {
        std::env::split_paths(&path).any(|dir| dir.join("cfx-applet-cosmic").is_file())
    })
}

fn active_panels() -> Result<Vec<Panel>, String> {
    let config = Config::new(PANEL_ID, CONFIG_VERSION).map_err(|error| error.to_string())?;

    let entries = config
        .get::<Vec<String>>("entries")
        .map_err(|error| error.to_string())?;

    entries.into_iter().map(Panel::load).collect()
}

pub fn execute(operation: AppletOperation) -> Result<AppletState, String> {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "Unknown".into());

    let session = std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "Unknown".into());

    let portable = std::env::var_os("APPIMAGE").is_some();

    let compatible = desktop
        .split(':')
        .any(|name| name.eq_ignore_ascii_case("COSMIC"))
        && session.eq_ignore_ascii_case("wayland")
        && !portable;

    let installed = installed();

    let mut state = AppletState {
        providers: registry::discover(installed, portable),
        desktop,
        session,
        compatible,
        installed,
        portable,
        panels: Vec::new(),
        registered: Vec::new(),
    };

    if !state.compatible {
        return match operation {
            AppletOperation::Refresh => Ok(state),
            _ => Err("Native COSMIC integration is unavailable".into()),
        };
    }

    let panels = active_panels()?;

    match operation {
        AppletOperation::Refresh => {}

        AppletOperation::Start(name) => {
            if !state.installed {
                return Err("CFX Audio applet is not installed".into());
            }

            if !panels.iter().any(|panel| panel.plugins.contains()) {
                let panel = panels
                    .iter()
                    .find(|panel| panel.name == name)
                    .ok_or_else(|| "Selected panel is unavailable".to_owned())?;

                let mut updated = panel.plugins.clone();
                updated.insert()?;
                panel.apply(&updated)?;
            }
        }

        AppletOperation::Stop => {
            for panel in &panels {
                if panel.plugins.contains() {
                    let mut updated = panel.plugins.clone();
                    updated.remove();
                    panel.apply(&updated)?;
                }
            }
        }
    }

    for panel in active_panels()? {
        if panel.plugins.contains() {
            state.registered.push(panel.name.clone());
        }

        state.panels.push(panel.name);
    }

    Ok(state)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn panel() -> PanelPlugins {
        PanelPlugins {
            wings: Some((
                vec!["left".into()],
                vec!["audio".into(), "notifications".into()],
            )),
            center: Some(vec!["clock".into()]),
        }
    }

    #[test]
    fn inserts_without_disturbing_existing_applets() {
        let mut plugins = panel();
        plugins.insert().unwrap();

        assert_eq!(
            plugins.wings.as_ref().unwrap().1,
            vec!["audio", "notifications", APPLET_ID]
        );

        assert_eq!(plugins.center, Some(vec!["clock".into()]));
    }

    #[test]
    fn starting_twice_does_not_duplicate_applet() {
        let mut plugins = panel();

        plugins.insert().unwrap();
        let expected = plugins.clone();

        plugins.insert().unwrap();

        assert_eq!(plugins, expected);
    }

    #[test]
    fn stopping_preserves_unrelated_applets() {
        let original = panel();
        let mut plugins = original.clone();

        plugins.insert().unwrap();
        plugins.remove();

        assert_eq!(plugins, original);
    }

    #[test]
    fn dock_uses_center_when_wings_are_unavailable() {
        let mut plugins = PanelPlugins {
            wings: None,
            center: Some(vec!["launcher".into()]),
        };

        plugins.insert().unwrap();

        assert_eq!(plugins.center.unwrap(), vec!["launcher", APPLET_ID]);
    }

    #[test]
    fn refuses_panel_without_available_placement() {
        let mut plugins = PanelPlugins {
            wings: None,
            center: None,
        };

        assert!(plugins.insert().is_err());
    }
}
