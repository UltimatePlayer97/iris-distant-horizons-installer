use std::{
    env,
    fs::{self, File},
    io::{self, IsTerminal, Read, Write},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use anyhow::{bail, Context, Result};
use sha2::{Digest, Sha512};

use crate::modrinth::{PackFile, USER_AGENT};

/// Where downloaded packs are kept when no output path is given.
pub fn cache_dir() -> PathBuf {
    if let Some(dir) = env::var_os("IRIS_DH_CACHE_DIR") {
        return PathBuf::from(dir);
    }

    if cfg!(target_os = "windows") {
        if let Some(base) = env::var_os("LOCALAPPDATA") {
            return PathBuf::from(base).join("iris-dh-horizon").join("cache");
        }
    }

    if cfg!(target_os = "macos") {
        if let Some(home) = env::var_os("HOME") {
            return PathBuf::from(home).join("Library/Caches/iris-dh-horizon");
        }
    }

    if let Some(dir) = env::var_os("XDG_CACHE_HOME") {
        return PathBuf::from(dir).join("iris-dh-horizon");
    }

    if let Some(home) = env::var_os("HOME") {
        return PathBuf::from(home).join(".cache/iris-dh-horizon");
    }

    env::temp_dir().join("iris-dh-horizon")
}

/// Download a pack file, verify its SHA-512, and return where it was written.
///
/// An existing file with the right hash is reused. A `.part` file is used while
/// downloading so a failed or interrupted download never leaves a usable-looking
/// `.mrpack` behind.
pub fn download(file: &PackFile, output: Option<&Path>) -> Result<PathBuf> {
    let destination = output
        .map(Path::to_path_buf)
        .unwrap_or_else(|| cache_dir().join(safe_filename(&file.filename)));

    if let Some(parent) = destination
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)
            .with_context(|| format!("could not create {}", parent.display()))?;
    }

    if destination.is_file() && verify(&destination, &file.hashes.sha512)? {
        eprintln!("Using cached {}", destination.display());
        return Ok(destination);
    }

    if destination.is_file() {
        fs::remove_file(&destination)
            .with_context(|| format!("could not replace {}", destination.display()))?;
    }

    let part = part_path(&destination);
    let result = download_to(file, &part);
    if let Err(error) = result {
        let _ = fs::remove_file(&part);
        return Err(error);
    }

    if let Err(error) = fs::rename(&part, &destination) {
        let _ = fs::remove_file(&part);
        return Err(error).with_context(|| {
            format!("could not move the download into {}", destination.display())
        });
    }

    Ok(destination)
}

fn download_to(file: &PackFile, destination: &Path) -> Result<()> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(30))
        .timeout_read(Duration::from_secs(300))
        .user_agent(USER_AGENT)
        .build();

    let response = agent
        .get(&file.url)
        .call()
        .with_context(|| format!("could not download {}", file.filename))?;

    let total = response
        .header("Content-Length")
        .and_then(|value| value.parse::<u64>().ok())
        .or(Some(file.size));

    let mut reader = response.into_reader();
    let mut writer = File::create(destination)
        .with_context(|| format!("could not create {}", destination.display()))?;
    let mut hasher = Sha512::new();
    let mut buffer = vec![0u8; 128 * 1024];
    let mut written = 0u64;
    let mut last_report = Instant::now();
    let interactive = io::stderr().is_terminal();

    if interactive {
        eprintln!("Downloading {} ({})", file.filename, human_size(file.size));
    } else {
        eprintln!("Downloading {} ...", file.filename);
    }

    loop {
        let read = reader
            .read(&mut buffer)
            .with_context(|| format!("could not read {}", file.filename))?;
        if read == 0 {
            break;
        }

        writer
            .write_all(&buffer[..read])
            .with_context(|| format!("could not write {}", destination.display()))?;
        hasher.update(&buffer[..read]);
        written += read as u64;

        if interactive && last_report.elapsed() >= Duration::from_millis(150) {
            report_progress(written, total);
            last_report = Instant::now();
        }
    }

    writer
        .flush()
        .with_context(|| format!("could not flush {}", destination.display()))?;
    drop(writer);

    if interactive {
        report_progress(written, total);
        eprintln!();
    }

    let actual = hex_lower(hasher.finalize().as_slice());
    let expected = file.hashes.sha512.to_ascii_lowercase();
    if actual != expected {
        bail!(
            "SHA-512 mismatch for {}:\n  expected {expected}\n  actual   {actual}",
            file.filename
        );
    }

    Ok(())
}

fn report_progress(written: u64, total: Option<u64>) {
    match total.filter(|total| *total > 0) {
        Some(total) => {
            let percent = (written as f64 / total as f64 * 100.0).min(100.0);
            eprint!(
                "\r  {:.1} / {:.1} MiB ({percent:.0}%)",
                bytes_to_mib(written),
                bytes_to_mib(total)
            );
        }
        None => eprint!("\r  {:.1} MiB", bytes_to_mib(written)),
    }

    let _ = io::stderr().flush();
}

pub fn verify(path: &Path, expected_sha512: &str) -> Result<bool> {
    let actual = sha512_file(path)?;
    Ok(actual.eq_ignore_ascii_case(expected_sha512))
}

pub fn sha512_file(path: &Path) -> Result<String> {
    let mut file =
        File::open(path).with_context(|| format!("could not open {}", path.display()))?;
    let mut hasher = Sha512::new();
    let mut buffer = vec![0u8; 128 * 1024];

    loop {
        let read = file
            .read(&mut buffer)
            .with_context(|| format!("could not read {}", path.display()))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }

    Ok(hex_lower(hasher.finalize().as_slice()))
}

fn hex_lower(bytes: &[u8]) -> String {
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(output, "{byte:02x}");
    }
    output
}

fn part_path(destination: &Path) -> PathBuf {
    let name = destination
        .file_name()
        .map(|name| format!("{}.part", name.to_string_lossy()))
        .unwrap_or_else(|| "pack.mrpack.part".to_string());
    destination.with_file_name(name)
}

fn safe_filename(name: &str) -> String {
    let name = name
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(name)
        .replace('\0', "_");
    if name.trim().is_empty() {
        "pack.mrpack".to_string()
    } else {
        name
    }
}

pub fn human_size(bytes: u64) -> String {
    const MIB: f64 = 1024.0 * 1024.0;
    if bytes as f64 >= MIB {
        format!("{:.1} MiB", bytes as f64 / MIB)
    } else {
        format!("{:.0} KiB", bytes as f64 / 1024.0)
    }
}

fn bytes_to_mib(bytes: u64) -> f64 {
    bytes as f64 / (1024.0 * 1024.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_directories_from_remote_filenames() {
        assert_eq!(safe_filename("../../evil.mrpack"), "evil.mrpack");
        assert_eq!(safe_filename("packs/My Pack.mrpack"), "My Pack.mrpack");
        assert_eq!(safe_filename("   "), "pack.mrpack");
    }

    #[test]
    fn hashes_a_file_with_sha512() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("hello.txt");
        fs::write(&path, b"hello").unwrap();
        assert_eq!(
            sha512_file(&path).unwrap(),
            "9b71d224bd62f3785d96d46ad3ea3d73319bfbc2890caadae2dff72519673ca72323c3d99ba5c11d7c7acc6e14b8c5da0c4663475c2e5c3adef46f73bcdec043"
        );
    }

    #[test]
    fn verifies_a_known_hash() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("hello.txt");
        fs::write(&path, b"hello").unwrap();
        assert!(verify(
            &path,
            "9B71D224BD62F3785D96D46AD3EA3D73319BFBC2890CAADAE2DFF72519673CA72323C3D99BA5C11D7C7ACC6E14B8C5DA0C4663475C2E5C3ADEF46F73BCDEC043"
        )
        .unwrap());
        assert!(!verify(&path, "00").unwrap());
    }

    #[test]
    fn formats_sizes_for_people() {
        assert_eq!(human_size(1024), "1 KiB");
        assert_eq!(human_size(1024 * 1024), "1.0 MiB");
    }
}
