use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::TcpListener,
    path::Path,
    process::{Command, Output},
    thread,
};

use serde_json::Value;
use sha2::{Digest, Sha512};

const BIN: &str = env!("CARGO_BIN_EXE_iris-dh-horizon");
const PACK: &[u8] = b"this is not a real mrpack, but it is enough for a checksum";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn split_response(mut stream: std::net::TcpStream, body: &[u8]) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).is_err() {
        return;
    }
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" || line == "\n" {
            break;
        }
    }

    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

/// Bind first, then build the API body that points at this same server.
fn serve<F>(make_api: F, pack_body: Vec<u8>) -> String
where
    F: FnOnce(&str) -> Vec<u8>,
{
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let api_body = make_api(&address);

    thread::spawn(move || {
        for body in [api_body, pack_body] {
            let Ok((stream, _)) = listener.accept() else {
                return;
            };
            split_response(stream, &body);
        }
    });

    address
}

fn api_json(address: &str, sha512: &str) -> Vec<u8> {
    serde_json::json!([{
        "id": "test",
        "version_number": "0.5.0+1.21.1.fabric",
        "version_type": "release",
        "game_versions": ["1.21.1"],
        "loaders": ["fabric"],
        "date_published": "2026-09-26T00:56:28Z",
        "files": [{
            "filename": "test pack.mrpack",
            "url": format!("{address}/pack.mrpack"),
            "primary": true,
            "size": PACK.len(),
            "hashes": { "sha512": sha512, "sha1": null }
        }]
    }])
    .to_string()
    .into_bytes()
}

fn run(arguments: &[&str], api_base: &str) -> Output {
    Command::new(BIN)
        .args(arguments)
        .env("IRIS_DH_API_BASE", api_base)
        .output()
        .unwrap()
}

#[test]
fn shows_help() {
    let output = Command::new(BIN).arg("--help").output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("import"));
    assert!(stdout.contains("Horizon"));
}

#[test]
fn lists_versions_as_json() {
    let address = serve(|address| api_json(address, &"0".repeat(128)), Vec::new());
    let output = run(&["list", "--json"], &format!("{address}/v2"));
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let versions: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(versions[0]["version_number"], "0.5.0+1.21.1.fabric");
    assert_eq!(versions[0]["game_versions"][0], "1.21.1");
}

#[test]
fn downloads_and_checks_the_pack() {
    let sha512 = hex(Sha512::digest(PACK).as_slice());
    let address = serve(|address| api_json(address, &sha512), PACK.to_vec());

    let directory = tempfile::tempdir().unwrap();
    let output_path = directory.path().join("pack.mrpack");
    let output = run(
        &[
            "download",
            "--output",
            output_path.to_str().unwrap(),
            "--json",
        ],
        &format!("{address}/v2"),
    );

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(fs::read(&output_path).unwrap(), PACK);

    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["version"], "0.5.0+1.21.1.fabric");
    assert_eq!(json["sha512"], sha512);
}

#[test]
fn rejects_a_pack_with_the_wrong_hash() {
    let address = serve(|address| api_json(address, &"0".repeat(128)), PACK.to_vec());

    let directory = tempfile::tempdir().unwrap();
    let output_path = directory.path().join("pack.mrpack");
    let output = run(
        &["download", "--output", output_path.to_str().unwrap()],
        &format!("{address}/v2"),
    );

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("SHA-512 mismatch"));
    assert!(!output_path.exists());
    assert!(!Path::new(&format!("{}.part", output_path.display())).exists());
}

#[test]
fn imports_without_touching_horizon_when_download_only() {
    let sha512 = hex(Sha512::digest(PACK).as_slice());
    let address = serve(|address| api_json(address, &sha512), PACK.to_vec());

    let directory = tempfile::tempdir().unwrap();
    let output_path = directory.path().join("pack.mrpack");
    let output = run(
        &[
            "import",
            "--download-only",
            "--output",
            output_path.to_str().unwrap(),
        ],
        &format!("{address}/v2"),
    );

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(fs::read(&output_path).unwrap(), PACK);
}
