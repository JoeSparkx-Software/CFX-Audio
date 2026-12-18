// SPDX-License-Identifier: AGPL-3.0-or-later

use semver::Version;
use serde::{Deserialize, Serialize};

use std::{
    cmp::Ordering,
    io::Read,
    process::Command,
    time::{Duration, Instant},
};

pub const INSTALLED_VERSION: &str = env!("CARGO_PKG_VERSION");

const API_URL: &str = "https://api.github.com/repos/JoeSparkx-Software/Cosmic-Audio-FX/releases";

const RELEASES_URL: &str = "https://github.com/JoeSparkx-Software/Cosmic-Audio-FX/releases";

const MAX_RESPONSE: u64 = 4 * 1024 * 1024;
const PAGE_SIZE: usize = 30;
const MAX_PAGES: usize = 10;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UpdateChannel {
    #[default]
    Stable,
    Preview,
}

#[derive(Debug, Clone, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    draft: bool,
    prerelease: bool,
}

#[derive(Debug, Clone)]
pub struct ReleaseInfo {
    pub version: Version,
    pub tag: String,
    pub prerelease: bool,
}

#[derive(Debug, Clone)]
pub struct UpdateReport {
    pub latest: Option<ReleaseInfo>,
    pub available: bool,
}

fn select_latest(releases: &[GitHubRelease], channel: UpdateChannel) -> Option<ReleaseInfo> {
    releases
        .iter()
        .filter(|release| !release.draft)
        .filter_map(|release| {
            let tag = release.tag_name.as_str();

            let version = Version::parse(tag.strip_prefix('v').unwrap_or(tag)).ok()?;

            let prerelease = release.prerelease || !version.pre.is_empty();

            if channel == UpdateChannel::Stable && prerelease {
                return None;
            }

            Some(ReleaseInfo {
                version,
                tag: release.tag_name.clone(),
                prerelease,
            })
        })
        .max_by(|a, b| a.version.cmp_precedence(&b.version))
}

fn is_newer(candidate: &Version, installed: &Version) -> bool {
    candidate.cmp_precedence(installed) == Ordering::Greater
}

pub fn check(channel: UpdateChannel) -> Result<UpdateReport, String> {
    let installed = Version::parse(INSTALLED_VERSION).map_err(|error| error.to_string())?;

    let client = reqwest::blocking::Client::builder()
        .user_agent(concat!("Cosmic-Audio-FX/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(15))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|error| error.to_string())?;

    let deadline = Instant::now() + Duration::from_secs(20);

    let mut releases = Vec::new();
    let mut complete = false;

    for page in 1..=MAX_PAGES {
        let remaining = deadline.saturating_duration_since(Instant::now());

        if remaining.is_zero() {
            return Err("Update check timed out".into());
        }

        let response = client
            .get(API_URL)
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .query(&[("per_page", PAGE_SIZE), ("page", page)])
            .timeout(remaining)
            .send()
            .map_err(|error| error.to_string())?;

        let status = response.status();

        if status.as_u16() == 404 {
            return Err("GitHub repository unavailable or not public".into());
        }

        if status.as_u16() == 403 || status.as_u16() == 429 {
            return Err("GitHub temporarily refused the update request. Try again later.".into());
        }

        if !status.is_success() {
            return Err(format!("GitHub returned HTTP {status}"));
        }

        let mut data = Vec::new();

        response
            .take(MAX_RESPONSE + 1)
            .read_to_end(&mut data)
            .map_err(|error| error.to_string())?;

        if data.len() as u64 > MAX_RESPONSE {
            return Err("GitHub release response too large".into());
        }

        let mut page_releases: Vec<GitHubRelease> =
            serde_json::from_slice(&data).map_err(|error| error.to_string())?;

        let finished = page_releases.len() < PAGE_SIZE;

        releases.append(&mut page_releases);

        if finished {
            complete = true;
            break;
        }
    }

    if !complete {
        return Err("GitHub release search exceeded its limit".into());
    }

    let latest = select_latest(&releases, channel);

    let available = latest
        .as_ref()
        .is_some_and(|release| is_newer(&release.version, &installed));

    Ok(UpdateReport { latest, available })
}

pub fn open_release(release: Option<ReleaseInfo>) -> Result<(), String> {
    let mut url = reqwest::Url::parse(RELEASES_URL).map_err(|error| error.to_string())?;

    if let Some(release) = release {
        url.path_segments_mut()
            .map_err(|_| "Invalid release URL".to_string())?
            .push("tag")
            .push(&release.tag);
    }

    let status = Command::new("xdg-open")
        .arg(url.as_str())
        .status()
        .map_err(|error| format!("Unable to open release page: {error}"))?;

    if status.success() {
        Ok(())
    } else {
        Err("Unable to open the default web browser".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(tag: &str, prerelease: bool, draft: bool) -> GitHubRelease {
        GitHubRelease {
            tag_name: tag.into(),
            prerelease,
            draft,
        }
    }

    #[test]
    fn stable_channel_excludes_prereleases() {
        let releases = [
            release("v0.2.0-beta.1", true, false),
            release("v0.1.0", false, false),
        ];

        let latest = select_latest(&releases, UpdateChannel::Stable).unwrap();

        assert_eq!(latest.tag, "v0.1.0");
    }

    #[test]
    fn preview_channel_includes_prereleases() {
        let releases = [
            release("v0.1.0", false, false),
            release("v0.2.0-alpha.1", true, false),
        ];

        let latest = select_latest(&releases, UpdateChannel::Preview).unwrap();

        assert_eq!(latest.tag, "v0.2.0-alpha.1");
    }

    #[test]
    fn drafts_are_excluded() {
        let releases = [
            release("v9.0.0", false, true),
            release("v0.1.0", false, false),
        ];

        let latest = select_latest(&releases, UpdateChannel::Preview).unwrap();

        assert_eq!(latest.tag, "v0.1.0");
    }

    #[test]
    fn invalid_tags_ignored() {
        let releases = [release("experimental-build", false, false)];

        assert!(select_latest(&releases, UpdateChannel::Preview).is_none());
    }

    #[test]
    fn semantic_versions_sorted_numerically() {
        let releases = [
            release("v0.9.0", false, false),
            release("v0.10.0", false, false),
        ];

        let latest = select_latest(&releases, UpdateChannel::Stable).unwrap();

        assert_eq!(latest.tag, "v0.10.0");
    }

    #[test]
    fn final_release_newer_than_release_candidate() {
        let installed = Version::parse("0.1.0-rc.1").unwrap();
        let candidate = Version::parse("0.1.0").unwrap();

        assert!(is_newer(&candidate, &installed));
    }

    #[test]
    fn build_metadata_does_not_trigger_update() {
        let installed = Version::parse("0.1.0+build.1").unwrap();
        let candidate = Version::parse("0.1.0+build.2").unwrap();

        assert!(!is_newer(&candidate, &installed));
    }

    #[test]
    fn older_release_does_not_trigger_update() {
        let installed = Version::parse("0.2.0").unwrap();
        let candidate = Version::parse("0.1.0").unwrap();

        assert!(!is_newer(&candidate, &installed));
    }

    #[test]
    fn no_releases_handled() {
        assert!(select_latest(&[], UpdateChannel::Stable).is_none());
    }

    #[test]
    fn semver_prerelease_excluded_even_if_not_flagged() {
        let releases = [release("v0.2.0-beta.1", false, false)];

        assert!(select_latest(&releases, UpdateChannel::Stable).is_none());
    }
}
