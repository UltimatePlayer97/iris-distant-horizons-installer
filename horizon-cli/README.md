# iris-dh-horizon

Download the [Distant Horizons - Iris Shaders](https://modrinth.com/modpack/distant-horizons-iris-shaders) pack and import it into the [Horizon launcher](https://playhorizon.dev/).

Horizon reads a Modrinth `.mrpack` on its Modpacks page. This CLI resolves a pack version on Modrinth, downloads its primary file, checks the SHA-512, finds the Horizon launcher and runs `horizon-launcher modpack import` for you.

> Horizon is a Rust reimplementation of Minecraft: Java Edition and does not run Java mods. Importing the pack only produces Horizon's coverage report; it does not make Iris or Distant Horizons run in Horizon. Use the Java installer in the repository root to play the pack in a Java launcher.

## Usage

```bash
cargo run --release -- list
cargo run --release -- import --minecraft 1.21.1
```

The newest stable pack is imported by default. Pick a different version with `--minecraft`, `--pack`, or both:

```bash
cargo run --release -- import --pack 0.4.2 --minecraft 26.2
```

Use an existing `.mrpack` or point at the launcher explicitly:

```bash
cargo run --release -- import --mrpack ./pack.mrpack --horizon ~/Downloads/horizon-launcher
```

Other commands:

```bash
cargo run --release -- list --json
cargo run --release -- download --minecraft 1.20.1 --output ./pack.mrpack
cargo run --release -- import --download-only --minecraft 1.20.1
```

## Launcher detection

The launcher is found in this order:

1. `--horizon PATH`
2. `HORIZON_LAUNCHER`
3. `PATH`
4. the Linux desktop entry (`TryExec`, then `Exec`)
5. common install folders, including `~/Downloads`

If it cannot be found, the `.mrpack` is still downloaded and can be imported from Horizon's Modpacks page.

## Install

```bash
cargo install --path .
```

This installs the `iris-dh-horizon` binary.

## Checks

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
