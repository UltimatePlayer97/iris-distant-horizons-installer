use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

/// Download the Distant Horizons & Iris Shaders pack and import it into Horizon.
///
/// Horizon reads a Modrinth `.mrpack` on its Modpacks page. This tool resolves a
/// pack version on Modrinth, checks the download against its SHA-512 and runs
/// `horizon-launcher modpack import` for you.
#[derive(Debug, Parser)]
#[command(name = "iris-dh-horizon", version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// List the pack versions published on Modrinth
    List(ListArgs),
    /// Download a pack version as a .mrpack
    Download(DownloadArgs),
    /// Download a pack version and import it into Horizon
    Import(ImportArgs),
}

#[derive(Debug, Args, Clone, Default)]
pub struct PackSelection {
    /// Minecraft version to use (for example 1.21.1)
    #[arg(long, value_name = "VERSION")]
    pub minecraft: Option<String>,

    /// Pack version to use (for example 0.5.0 or 0.5.0+1.21.1.fabric)
    #[arg(long = "pack", value_name = "VERSION")]
    pub pack: Option<String>,
}

#[derive(Debug, Args)]
pub struct ListArgs {
    #[command(flatten)]
    pub selection: PackSelection,

    /// Print the versions as JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct DownloadArgs {
    #[command(flatten)]
    pub selection: PackSelection,

    /// Write the .mrpack here instead of the cache directory
    #[arg(long, short, value_name = "PATH")]
    pub output: Option<PathBuf>,

    /// Print the downloaded path as JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct ImportArgs {
    #[command(flatten)]
    pub selection: PackSelection,

    /// Import this .mrpack instead of downloading one
    #[arg(long, value_name = "PATH")]
    pub mrpack: Option<PathBuf>,

    /// Write the downloaded .mrpack here instead of the cache directory
    #[arg(long, short, value_name = "PATH")]
    pub output: Option<PathBuf>,

    /// The Horizon launcher executable (or its folder)
    #[arg(long, env = "HORIZON_LAUNCHER", value_name = "PATH")]
    pub horizon: Option<PathBuf>,

    /// Only download the pack; do not run the Horizon importer
    #[arg(long)]
    pub download_only: bool,

    /// Print the result as JSON
    #[arg(long)]
    pub json: bool,
}
