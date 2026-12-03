use std::{env, time::Duration};

use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};

/// The Modrinth project used by the Java installer.
pub const PROJECT_ID: &str = "distant-horizons-iris-shaders";
const DEFAULT_API_BASE: &str = "https://api.modrinth.com/v2";
pub const USER_AGENT: &str = concat!(
    "iris-dh-horizon/",
    env!("CARGO_PKG_VERSION"),
    " (github.com/UltimatePlayer97/iris-distant-horizons-installer)"
);

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Version {
    pub id: String,
    pub version_number: String,
    pub version_type: String,
    pub game_versions: Vec<String>,
    pub loaders: Vec<String>,
    pub date_published: String,
    pub files: Vec<PackFile>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PackFile {
    pub filename: String,
    pub url: String,
    pub primary: bool,
    pub size: u64,
    pub hashes: Hashes,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Hashes {
    pub sha512: String,
    #[serde(default)]
    pub sha1: Option<String>,
}

impl Version {
    pub fn minecraft(&self) -> String {
        if self.game_versions.is_empty() {
            "unknown".to_string()
        } else {
            self.game_versions.join(", ")
        }
    }

    pub fn loader(&self) -> String {
        if self.loaders.is_empty() {
            "unknown".to_string()
        } else {
            self.loaders.join(", ")
        }
    }

    pub fn primary_file(&self) -> Result<&PackFile> {
        self.files
            .iter()
            .find(|file| file.primary)
            .or_else(|| self.files.first())
            .with_context(|| format!("pack version {} has no files", self.version_number))
    }
}

/// The version filters accepted by the command line.
#[derive(Debug, Clone, Copy, Default)]
pub struct Selector<'a> {
    pub minecraft: Option<&'a str>,
    pub pack: Option<&'a str>,
}

impl<'a> From<&'a crate::cli::PackSelection> for Selector<'a> {
    fn from(selection: &'a crate::cli::PackSelection) -> Self {
        Self {
            minecraft: selection.minecraft.as_deref(),
            pack: selection.pack.as_deref(),
        }
    }
}

pub fn api_base() -> String {
    env::var("IRIS_DH_API_BASE")
        .unwrap_or_else(|_| DEFAULT_API_BASE.to_string())
        .trim_end_matches('/')
        .to_string()
}

pub fn fetch_versions() -> Result<Vec<Version>> {
    let url = format!("{}/project/{PROJECT_ID}/version", api_base());
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(30))
        .timeout_read(Duration::from_secs(120))
        .user_agent(USER_AGENT)
        .build();

    let response = agent
        .get(&url)
        .call()
        .with_context(|| format!("could not reach Modrinth at {url}"))?;

    response
        .into_json::<Vec<Version>>()
        .context("Modrinth returned an unexpected response")
}

/// Every version that matches the filters, newest first.
pub fn filter<'a>(versions: &'a [Version], selector: Selector<'_>) -> Vec<&'a Version> {
    let mut matching: Vec<&Version> = versions
        .iter()
        .filter(|version| {
            selector
                .minecraft
                .is_none_or(|minecraft| version.game_versions.iter().any(|v| v == minecraft))
                && selector
                    .pack
                    .is_none_or(|pack| pack_matches(&version.version_number, pack))
                && version
                    .loaders
                    .iter()
                    .any(|loader| loader.eq_ignore_ascii_case("fabric"))
                && !version.files.is_empty()
        })
        .collect();

    matching.sort_by(|a, b| b.date_published.cmp(&a.date_published));
    matching
}

/// Pick one version. A stable release wins over a beta/alpha with the same filters.
pub fn select<'a>(versions: &'a [Version], selector: Selector<'_>) -> Result<&'a Version> {
    let matching = filter(versions, selector);
    if matching.is_empty() {
        let available = versions
            .iter()
            .take(8)
            .map(|version| version.version_number.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        return Err(anyhow!(
            "no pack version matches the filters (minecraft: {}, pack: {})\navailable versions include: {available}",
            selector.minecraft.unwrap_or("any"),
            selector.pack.unwrap_or("any")
        ));
    }

    Ok(matching
        .iter()
        .copied()
        .find(|version| version.version_type == "release")
        .unwrap_or(matching[0]))
}

fn pack_matches(version_number: &str, requested: &str) -> bool {
    let requested = requested.trim();
    if version_number.eq_ignore_ascii_case(requested) {
        return true;
    }

    // "0.5.0" also matches "0.5.0+1.21.1.fabric".
    version_number
        .split_once('+')
        .map(|(pack, _)| pack.eq_ignore_ascii_case(requested))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn version(number: &str, minecraft: &str, published: &str, kind: &str) -> Version {
        Version {
            id: number.to_string(),
            version_number: number.to_string(),
            version_type: kind.to_string(),
            game_versions: vec![minecraft.to_string()],
            loaders: vec!["fabric".to_string()],
            date_published: published.to_string(),
            files: vec![PackFile {
                filename: format!("{number}.mrpack"),
                url: format!("https://example.invalid/{number}.mrpack"),
                primary: true,
                size: 1,
                hashes: Hashes {
                    sha512: "00".to_string(),
                    sha1: None,
                },
            }],
        }
    }

    fn fixture() -> Vec<Version> {
        vec![
            version(
                "0.5.0+1.21.1.fabric",
                "1.21.1",
                "2026-09-26T00:56:28Z",
                "release",
            ),
            version(
                "0.4.2+26.2.fabric",
                "26.2",
                "2026-06-22T11:00:11Z",
                "release",
            ),
            version(
                "0.6.0+1.21.1.fabric",
                "1.21.1",
                "2026-10-01T00:00:00Z",
                "beta",
            ),
        ]
    }

    #[test]
    fn newest_release_wins_over_newer_beta() {
        let versions = fixture();
        let selected = select(&versions, Selector::default()).unwrap();
        assert_eq!(selected.version_number, "0.5.0+1.21.1.fabric");
    }

    #[test]
    fn filters_by_minecraft_version() {
        let versions = fixture();
        let selected = select(
            &versions,
            Selector {
                minecraft: Some("26.2"),
                pack: None,
            },
        )
        .unwrap();
        assert_eq!(selected.version_number, "0.4.2+26.2.fabric");
    }

    #[test]
    fn accepts_the_short_pack_version() {
        let versions = fixture();
        let selected = select(
            &versions,
            Selector {
                minecraft: None,
                pack: Some("0.5.0"),
            },
        )
        .unwrap();
        assert_eq!(selected.version_number, "0.5.0+1.21.1.fabric");
    }

    #[test]
    fn rejects_an_unknown_version_with_a_helpful_error() {
        let versions = fixture();
        let error = select(
            &versions,
            Selector {
                minecraft: None,
                pack: Some("9.9.9"),
            },
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("no pack version matches"));
    }
}
