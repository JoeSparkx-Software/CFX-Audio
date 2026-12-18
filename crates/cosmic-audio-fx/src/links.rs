// SPDX-License-Identifier: AGPL-3.0-or-later

use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectLink {
    Repository,
    Issues,
    KoFi,
    License,
    FxSound,
}

impl ProjectLink {
    pub fn url(self) -> &'static str {
        match self {
            Self::Repository => "https://github.com/JoeSparkx-Software/Cosmic-Audio-FX",

            Self::Issues => "https://github.com/JoeSparkx-Software/Cosmic-Audio-FX/issues",

            Self::KoFi => "https://ko-fi.com/joesparkx",

            Self::License => "https://www.gnu.org/licenses/agpl-3.0.html",

            Self::FxSound => "https://github.com/fxsound2/fxsound-app",
        }
    }

    pub fn open(self) -> Result<(), String> {
        let status = Command::new("xdg-open")
            .arg(self.url())
            .status()
            .map_err(|error| format!("Unable to open browser: {error}"))?;

        if status.success() {
            Ok(())
        } else {
            Err("Unable to open the requested web page".into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn donation_url_matches_project_owner() {
        assert_eq!(ProjectLink::KoFi.url(), "https://ko-fi.com/joesparkx");
    }

    #[test]
    fn project_links_use_https() {
        for link in [
            ProjectLink::Repository,
            ProjectLink::Issues,
            ProjectLink::KoFi,
            ProjectLink::License,
            ProjectLink::FxSound,
        ] {
            assert!(link.url().starts_with("https://"));
        }
    }
}
