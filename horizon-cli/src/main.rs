mod cli;
mod download;
mod horizon;
mod modrinth;

use std::process::ExitCode;

use anyhow::{bail, Context, Result};
use clap::Parser;
use serde_json::json;

use crate::cli::{Cli, Command, DownloadArgs, ImportArgs, ListArgs};
use crate::modrinth::Selector;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::List(arguments) => list(arguments),
        Command::Download(arguments) => download_command(arguments),
        Command::Import(arguments) => import_command(arguments),
    }
}

fn list(arguments: ListArgs) -> Result<()> {
    let versions = modrinth::fetch_versions()?;
    let selected = modrinth::filter(&versions, Selector::from(&arguments.selection));

    if selected.is_empty() {
        bail!("no pack versions match those filters");
    }

    if arguments.json {
        println!("{}", serde_json::to_string_pretty(&selected)?);
        return Ok(());
    }

    let version_width = selected
        .iter()
        .map(|version| version.version_number.len())
        .max()
        .unwrap_or(20)
        .max(20);
    let minecraft_width = selected
        .iter()
        .map(|version| version.minecraft().len())
        .max()
        .unwrap_or(9)
        .max(9);

    println!(
        "{:<version_width$}  {:<minecraft_width$}  {:<8}  {:<8}  {:<10}  {:>10}",
        "VERSION",
        "MINECRAFT",
        "LOADER",
        "CHANNEL",
        "PUBLISHED",
        "SIZE",
        version_width = version_width,
        minecraft_width = minecraft_width
    );

    for version in &selected {
        let size = version
            .primary_file()
            .map(|file| download::human_size(file.size))
            .unwrap_or_else(|_| "-".to_string());
        let published = version
            .date_published
            .get(..10)
            .unwrap_or(&version.date_published);

        println!(
            "{:<version_width$}  {:<minecraft_width$}  {:<8}  {:<8}  {:<10}  {:>10}",
            version.version_number,
            version.minecraft(),
            version.loader(),
            version.version_type,
            published,
            size,
            version_width = version_width,
            minecraft_width = minecraft_width
        );
    }

    println!();
    println!(
        "{} version(s). Run `iris-dh-horizon import --minecraft <version>` to import one into Horizon.",
        selected.len()
    );

    Ok(())
}

fn download_command(arguments: DownloadArgs) -> Result<()> {
    let versions = modrinth::fetch_versions()?;
    let version = modrinth::select(&versions, Selector::from(&arguments.selection))?;
    let file = version.primary_file()?;
    let path = download::download(file, arguments.output.as_deref())?;

    if arguments.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "version": version.version_number,
                "minecraft": version.minecraft(),
                "loader": version.loader(),
                "mrpack": path,
                "sha512": file.hashes.sha512,
            }))?
        );
    } else {
        println!("{}", path.display());
    }

    Ok(())
}

fn import_command(arguments: ImportArgs) -> Result<()> {
    if arguments.mrpack.is_some()
        && (arguments.selection.minecraft.is_some() || arguments.selection.pack.is_some())
    {
        bail!("--mrpack cannot be combined with --minecraft or --pack");
    }

    if arguments.mrpack.is_some() && arguments.output.is_some() {
        bail!("--mrpack cannot be combined with --output");
    }

    let mut resolved_version: Option<String> = None;
    let mrpack = if let Some(path) = &arguments.mrpack {
        path.canonicalize()
            .with_context(|| format!("could not find {}", path.display()))?
    } else {
        let versions = modrinth::fetch_versions()?;
        let version = modrinth::select(&versions, Selector::from(&arguments.selection))?;
        let file = version.primary_file()?;
        resolved_version = Some(version.version_number.clone());
        download::download(file, arguments.output.as_deref())?
    };

    if arguments.download_only {
        if arguments.json {
            println!(
                "{}",
                serde_json::to_string_pretty(&json!({
                    "version": resolved_version,
                    "mrpack": mrpack,
                }))?
            );
        } else {
            println!("{}", mrpack.display());
        }
        return Ok(());
    }

    let launcher = horizon::find_launcher(arguments.horizon.as_deref()).with_context(|| {
        format!(
            "the pack was downloaded to {}. You can still import it from Horizon's Modpacks page.",
            mrpack.display()
        )
    })?;

    let outcome = horizon::run_import(&launcher, &mrpack)?;
    if !outcome.stderr.trim().is_empty() {
        eprint!("{}", outcome.stderr);
    }

    let report = outcome.report;

    if arguments.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "version": resolved_version,
                "mrpack": mrpack,
                "launcher": launcher,
                "horizon": report,
            }))?
        );
        return Ok(());
    }

    println!("Imported into Horizon: {}", report.name);
    println!("  {}", report.summary);
    println!(
        "  Coverage: {} ported, {} partial, {} not yet, {} not needed",
        report.count("ported"),
        report.count("partial"),
        report.count("not yet"),
        report.count("not needed")
    );
    println!("  Report: {}", report.report);
    println!();

    if report.ported_mods == 0 {
        println!(
            "Horizon imported the pack and wrote its coverage report, but no mod in it can run in Horizon yet."
        );
        println!(
            "Iris and Distant Horizons are Java rendering mods; Horizon needs native ports for their features."
        );
        println!("Use the Java installer to play this pack in a Java launcher.");
    } else {
        println!(
            "Horizon ported {} mod(s). The coverage report lists the rest.",
            report.ported_mods
        );
    }

    println!();
    println!(
        "If Horizon's Modpacks page was already open, reopen it (or restart the launcher) to see the import."
    );

    Ok(())
}
