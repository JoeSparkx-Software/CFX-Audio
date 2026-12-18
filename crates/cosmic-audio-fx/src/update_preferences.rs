// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::appearance::config_directory;
use crate::updates::{self, INSTALLED_VERSION, ReleaseInfo, UpdateChannel, UpdateReport};

use semver::Version;
use serde::{Deserialize, Serialize};

use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

const VERSION: u32 = 1;
const CHECK_INTERVAL: u64 = 24 * 60 * 60;
const MAX_SIZE: u64 = 65_536;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct CachedRelease {
    tag: String,
    prerelease: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct CachedReport {
    latest: Option<CachedRelease>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdatePreferences {
    version: u32,
    pub channel: UpdateChannel,
    pub automatic: bool,
    pub last_attempt: Option<u64>,
    cached: Option<CachedReport>,
}

impl Default for UpdatePreferences {
    fn default() -> Self {
        Self {
            version: VERSION,
            channel: UpdateChannel::Stable,
            automatic: false,
            last_attempt: None,
            cached: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CheckOutcome {
    pub preferences: UpdatePreferences,
    pub report: Result<UpdateReport, String>,
    pub persistence_error: Option<String>,
}

fn unix_now() -> io::Result<u64> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .map_err(io::Error::other)
}

impl UpdatePreferences {
    pub fn path() -> io::Result<PathBuf> {
        Ok(config_directory()?.join("updates.json"))
    }

    pub fn load(path: &Path) -> io::Result<Self> {
        let file = match File::open(path) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(Self::default());
            }
            Err(error) => return Err(error),
        };

        let mut data = Vec::new();
        file.take(MAX_SIZE + 1).read_to_end(&mut data)?;

        if data.len() as u64 > MAX_SIZE {
            return Err(io::Error::other("Update configuration too large"));
        }

        let preferences: Self = serde_json::from_slice(&data).map_err(io::Error::other)?;

        if preferences.version != VERSION {
            return Err(io::Error::other("Unsupported update configuration version"));
        }

        Ok(preferences)
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        let parent = path
            .parent()
            .ok_or_else(|| io::Error::other("Invalid update configuration path"))?;

        fs::create_dir_all(parent)?;

        let mut file = tempfile::NamedTempFile::new_in(parent)?;

        serde_json::to_writer_pretty(&mut file, self).map_err(io::Error::other)?;

        file.write_all(b"\n")?;
        file.as_file().sync_all()?;

        file.persist(path).map_err(|error| error.error)?;

        Ok(())
    }

    pub fn automatic_due_at(&self, now: u64) -> bool {
        self.automatic
            && self
                .last_attempt
                .is_none_or(|previous| now.saturating_sub(previous) >= CHECK_INTERVAL)
    }

    pub fn automatic_due(&self) -> bool {
        unix_now().is_ok_and(|now| self.automatic_due_at(now))
    }

    pub fn set_channel(&mut self, channel: UpdateChannel) {
        if self.channel != channel {
            self.channel = channel;
            self.cached = None;
        }
    }

    pub fn cache_report(&mut self, report: &UpdateReport) {
        self.cached = Some(CachedReport {
            latest: report.latest.as_ref().map(|release| CachedRelease {
                tag: release.tag.clone(),
                prerelease: release.prerelease,
            }),
        });
    }

    pub fn cached_report(&self) -> Option<UpdateReport> {
        let cached = self.cached.as_ref()?;

        let latest = match &cached.latest {
            None => None,

            Some(release) => {
                let tag = release.tag.as_str();

                let version = Version::parse(tag.strip_prefix('v').unwrap_or(tag)).ok()?;

                let prerelease = release.prerelease || !version.pre.is_empty();

                if self.channel == UpdateChannel::Stable && prerelease {
                    return None;
                }

                Some(ReleaseInfo {
                    version,
                    tag: release.tag.clone(),
                    prerelease,
                })
            }
        };

        let installed = Version::parse(INSTALLED_VERSION).ok()?;

        let available = latest
            .as_ref()
            .is_some_and(|release| release.version.cmp_precedence(&installed).is_gt());

        Some(UpdateReport { latest, available })
    }

    pub fn check_and_record(mut self, persist: bool) -> CheckOutcome {
        if persist {
            let saved = (|| {
                self.last_attempt = Some(unix_now()?);
                self.save(&Self::path()?)
            })();

            if let Err(error) = saved {
                return CheckOutcome {
                    preferences: self,
                    report: Err("Could not record update check".into()),
                    persistence_error: Some(error.to_string()),
                };
            }
        }

        let report = updates::check(self.channel);

        let mut persistence_error = None;

        if let Ok(result) = &report {
            self.cache_report(result);

            if persist && let Err(error) = Self::path().and_then(|path| self.save(&path)) {
                persistence_error = Some(error.to_string());
            }
        }

        CheckOutcome {
            preferences: self,
            report,
            persistence_error,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn automatic_checks_disabled_by_default() {
        assert!(!UpdatePreferences::default().automatic_due_at(100_000));
    }

    #[test]
    fn first_enabled_check_is_due() {
        let preferences = UpdatePreferences {
            automatic: true,
            ..UpdatePreferences::default()
        };

        assert!(preferences.automatic_due_at(100_000));
    }

    #[test]
    fn checks_limited_to_once_per_day() {
        let preferences = UpdatePreferences {
            automatic: true,
            last_attempt: Some(100),
            ..UpdatePreferences::default()
        };

        assert!(!preferences.automatic_due_at(100 + CHECK_INTERVAL - 1));

        assert!(preferences.automatic_due_at(100 + CHECK_INTERVAL));
    }

    #[test]
    fn earlier_clock_does_not_trigger_check() {
        let preferences = UpdatePreferences {
            automatic: true,
            last_attempt: Some(100_000),
            ..UpdatePreferences::default()
        };

        assert!(!preferences.automatic_due_at(100));
    }

    #[test]
    fn preferences_survive_reopening() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("updates.json");

        let preferences = UpdatePreferences {
            channel: UpdateChannel::Preview,
            automatic: true,
            last_attempt: Some(12345),
            ..UpdatePreferences::default()
        };

        preferences.save(&path).unwrap();

        assert_eq!(UpdatePreferences::load(&path).unwrap(), preferences);
    }

    #[test]
    fn changing_channel_clears_cached_result() {
        let mut preferences = UpdatePreferences::default();

        preferences.cache_report(&UpdateReport {
            latest: None,
            available: false,
        });

        assert!(preferences.cached_report().is_some());

        preferences.set_channel(UpdateChannel::Preview);

        assert!(preferences.cached_report().is_none());
    }

    #[test]
    fn cached_version_compared_against_installed_version() {
        let mut preferences = UpdatePreferences::default();
        preferences.set_channel(UpdateChannel::Preview);

        preferences.cache_report(&UpdateReport {
            latest: Some(ReleaseInfo {
                version: Version::parse(INSTALLED_VERSION).unwrap(),
                tag: format!("v{INSTALLED_VERSION}"),
                prerelease: false,
            }),
            available: true,
        });

        assert!(!preferences.cached_report().unwrap().available);
    }

    #[test]
    fn invalid_preferences_not_overwritten() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("updates.json");

        fs::write(&path, "{ broken json").unwrap();

        assert!(UpdatePreferences::load(&path).is_err());

        assert_eq!(fs::read_to_string(&path).unwrap(), "{ broken json");
    }
}
