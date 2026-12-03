use std::{
    collections::BTreeMap,
    env,
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{anyhow, bail, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The coverage report Horizon writes after `modpack import --json`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ImportReport {
    pub pack: String,
    pub name: String,
    pub summary: String,
    #[serde(default)]
    pub counts: BTreeMap<String, u64>,
    #[serde(default)]
    pub portable: u64,
    #[serde(default)]
    pub ported_mods: u64,
    #[serde(default)]
    pub jars: Option<Value>,
    pub report: String,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

impl ImportReport {
    pub fn count(&self, kind: &str) -> u64 {
        self.counts.get(kind).copied().unwrap_or(0)
    }
}

#[derive(Debug)]
pub struct ImportOutcome {
    pub report: ImportReport,
    pub stderr: String,
}

/// Find the Horizon launcher executable.
///
/// Order: the explicit path or `HORIZON_LAUNCHER`, `PATH`, the Linux desktop
/// entry, then a few usual install locations (including `~/Downloads`, where the
/// launcher's tarball is often unpacked).
pub fn find_launcher(explicit: Option<&Path>) -> Result<PathBuf> {
    if let Some(path) = explicit {
        return resolve_explicit(path);
    }

    if let Some(path) = env::var_os("HORIZON_LAUNCHER") {
        return resolve_explicit(Path::new(&path));
    }

    if let Some(path) = find_in_path() {
        return Ok(path);
    }

    if let Some(path) = from_desktop_entry() {
        return Ok(path);
    }

    for path in common_paths() {
        if path.is_file() {
            return Ok(path);
        }
    }

    bail!(
        "could not find the Horizon launcher.\n\
         Pass --horizon /path/to/horizon-launcher, set HORIZON_LAUNCHER, or add it to PATH.\n\
         The downloaded .mrpack can also be imported from Horizon's Modpacks page."
    )
}

fn resolve_explicit(path: &Path) -> Result<PathBuf> {
    if path.is_file() {
        return Ok(path.to_path_buf());
    }

    if path.is_dir() {
        let candidates = [
            path.join("horizon-launcher"),
            path.join("horizon-launcher.exe"),
            path.join("Contents/MacOS/horizon-launcher"),
        ];
        for candidate in candidates {
            if candidate.is_file() {
                return Ok(candidate);
            }
        }
        bail!(
            "{} does not contain a horizon-launcher executable",
            path.display()
        );
    }

    bail!("Horizon launcher not found at {}", path.display())
}

fn find_in_path() -> Option<PathBuf> {
    let names: &[&str] = if cfg!(windows) {
        &["horizon-launcher.exe", "horizon-launcher"]
    } else {
        &["horizon-launcher"]
    };

    let path = env::var_os("PATH")?;
    for directory in env::split_paths(&path) {
        for name in names {
            let candidate = directory.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    None
}

#[cfg(target_os = "linux")]
fn from_desktop_entry() -> Option<PathBuf> {
    for directory in desktop_directories() {
        let entry = directory.join("horizon-launcher.desktop");
        let Ok(text) = std::fs::read_to_string(&entry) else {
            continue;
        };
        if let Some(path) = launcher_from_desktop_entry(&text) {
            return Some(path);
        }
    }
    None
}

#[cfg(not(target_os = "linux"))]
fn from_desktop_entry() -> Option<PathBuf> {
    None
}

#[cfg(target_os = "linux")]
fn desktop_directories() -> Vec<PathBuf> {
    let mut directories = Vec::new();

    if let Some(data_home) = env::var_os("XDG_DATA_HOME") {
        directories.push(PathBuf::from(data_home).join("applications"));
    } else if let Some(home) = env::var_os("HOME") {
        directories.push(PathBuf::from(home).join(".local/share/applications"));
    }

    if let Some(data_dirs) = env::var_os("XDG_DATA_DIRS") {
        for directory in env::split_paths(&data_dirs) {
            directories.push(directory.join("applications"));
        }
    } else {
        directories.push(PathBuf::from("/usr/local/share/applications"));
        directories.push(PathBuf::from("/usr/share/applications"));
    }

    directories
}

#[cfg(target_os = "linux")]
fn launcher_from_desktop_entry(text: &str) -> Option<PathBuf> {
    let mut try_exec = None;
    let mut exec = None;

    for line in text.lines() {
        let line = line.trim();
        if let Some(value) = line.strip_prefix("TryExec=") {
            try_exec = Some(value.trim());
        } else if let Some(value) = line.strip_prefix("Exec=") {
            exec = Some(value.trim());
        }
    }

    try_exec.and_then(existing_path).or_else(|| {
        exec.and_then(first_exec_token)
            .and_then(|token| existing_path(&token))
    })
}

#[cfg(target_os = "linux")]
fn existing_path(value: &str) -> Option<PathBuf> {
    let value = value.trim().trim_matches('"');
    let path = PathBuf::from(value);
    if path.is_absolute() && path.is_file() {
        Some(path)
    } else {
        None
    }
}

#[cfg(target_os = "linux")]
fn first_exec_token(exec: &str) -> Option<String> {
    let exec = exec.trim();
    if let Some(rest) = exec.strip_prefix('"') {
        return rest.split('"').next().map(str::to_string);
    }
    exec.split_whitespace().next().map(str::to_string)
}

fn common_paths() -> Vec<PathBuf> {
    let executable = if cfg!(windows) {
        "horizon-launcher.exe"
    } else {
        "horizon-launcher"
    };

    let mut paths = Vec::new();

    if let Some(home) = env::var_os("HOME").or_else(|| env::var_os("USERPROFILE")) {
        let home = PathBuf::from(home);
        paths.push(home.join("Downloads").join(executable));
        paths.push(home.join(".local/bin").join(executable));
        paths.push(home.join("Applications").join(executable));
        paths.push(
            home.join("Applications/Horizon.app/Contents/MacOS")
                .join(executable),
        );
    }

    if cfg!(windows) {
        for variable in ["LOCALAPPDATA", "PROGRAMFILES", "PROGRAMFILES(X86)"] {
            if let Some(base) = env::var_os(variable) {
                let base = PathBuf::from(base);
                paths.push(base.join("Horizon").join(executable));
                paths.push(base.join("Programs").join("Horizon").join(executable));
            }
        }
    }

    paths.push(PathBuf::from("/Applications/Horizon.app/Contents/MacOS").join(executable));
    for directory in [
        "/usr/local/bin",
        "/usr/bin",
        "/opt/horizon-launcher",
        "/opt/Horizon",
    ] {
        paths.push(Path::new(directory).join(executable));
    }

    paths
}

/// Run `horizon-launcher modpack import --json <mrpack>`.
pub fn run_import(launcher: &Path, mrpack: &Path) -> Result<ImportOutcome> {
    let output = Command::new(launcher)
        .arg("modpack")
        .arg("import")
        .arg("--json")
        .arg(mrpack)
        .output()
        .with_context(|| format!("could not run {}", launcher.display()))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();

    if !output.status.success() {
        bail!(
            "Horizon could not import {} ({}).\n{}{}",
            mrpack.display(),
            output.status,
            stdout,
            stderr
        );
    }

    let json = last_json_object(&stdout).ok_or_else(|| {
        anyhow!("Horizon ran, but it did not print a JSON report.\n{stdout}{stderr}")
    })?;

    let report =
        serde_json::from_str(json).context("Horizon printed an unexpected coverage report")?;

    Ok(ImportOutcome { report, stderr })
}

/// Horizon prints human-readable progress and then one JSON object. Return that
/// last object without caring about the lines before it.
pub fn last_json_object(output: &str) -> Option<&str> {
    let output = output.trim_end();

    if output.starts_with('{') && serde_json::from_str::<Value>(output).is_ok() {
        return Some(output);
    }

    let mut search_from = 0;
    let mut found = None;
    while let Some(offset) = output[search_from..].find("\n{") {
        let start = search_from + offset + 1;
        let candidate = output[start..].trim_end();
        if serde_json::from_str::<Value>(candidate).is_ok() {
            found = Some(candidate);
        }
        search_from = start + 1;
    }

    found
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"Importing Distant Horizons & Iris Shaders into /tmp/horizon/ports/pack
Distant Horizons & Iris Shaders (mrpack): Minecraft 1.20.1, fabric 0.19.5; files {"mods": 22}
22 files, 0 jars read
Distant Horizons & Iris Shaders (fabric 0.19.5, Minecraft 1.20.1): 23 files: [("ported", 0), ("partial", 1), ("not yet", 3), ("not needed", 19)]
{
  "pack": "distant-horizons-iris-shaders-test",
  "name": "Distant Horizons & Iris Shaders",
  "summary": "Minecraft 1.20.1  ·  fabric 0.19.5  ·  23 files",
  "counts": {
    "not needed": 19,
    "not yet": 3,
    "partial": 1,
    "ported": 0
  },
  "portable": 0,
  "ported_mods": 0,
  "jars": null,
  "report": "/tmp/horizon/ports/pack/coverage.md"
}"#;

    #[test]
    fn reads_the_last_json_object() {
        let json = last_json_object(SAMPLE).unwrap();
        let report: ImportReport = serde_json::from_str(json).unwrap();
        assert_eq!(report.name, "Distant Horizons & Iris Shaders");
        assert_eq!(report.count("partial"), 1);
        assert_eq!(report.count("ported"), 0);
    }

    #[test]
    fn returns_none_when_there_is_no_report() {
        assert!(last_json_object("no json here\n").is_none());
    }

    #[test]
    fn accepts_plain_json() {
        let json =
            last_json_object(r#"{"pack":"x","name":"x","summary":"x","report":"x"}"#).unwrap();
        let report: ImportReport = serde_json::from_str(json).unwrap();
        assert_eq!(report.pack, "x");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn reads_the_launcher_path_from_a_desktop_entry() {
        let directory = tempfile::tempdir().unwrap();
        let launcher = directory.path().join("horizon-launcher");
        std::fs::write(&launcher, b"not really a binary").unwrap();
        let entry = format!(
            "[Desktop Entry]\nType=Application\nTryExec={}\nExec=\"{}\"\n",
            launcher.display(),
            launcher.display()
        );
        assert_eq!(launcher_from_desktop_entry(&entry), Some(launcher));
    }

    #[test]
    fn accepts_an_explicit_launcher_file() {
        let directory = tempfile::tempdir().unwrap();
        let launcher = directory.path().join("horizon-launcher");
        std::fs::write(&launcher, b"not really a binary").unwrap();
        assert_eq!(find_launcher(Some(&launcher)).unwrap(), launcher);
    }
}
