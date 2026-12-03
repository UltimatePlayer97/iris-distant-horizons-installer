# Iris Distant Horizons Installer

![Total Downloads](https://img.shields.io/endpoint?url=https://raw.githubusercontent.com/UltimatePlayer97/iris-distant-horizons-installer/refs/heads/master/.badges/total_downloads.json)
![Commit History](https://img.shields.io/github/commit-activity/t/UltimatePlayer97/iris-distant-horizons-installer)
![Repo Size](https://img.shields.io/github/repo-size/UltimatePlayer97/iris-distant-horizons-installer)
![File count](https://img.shields.io/github/directory-file-count/UltimatePlayer97/iris-distant-horizons-installer)

![GitHub License](https://img.shields.io/github/license/UltimatePlayer97/iris-distant-horizons-installer)
![GitHub Stars](https://img.shields.io/github/stars/UltimatePlayer97/iris-distant-horizons-installer)

<a href="https://modrinth.com/modpack/additive">
<img alt="additive" height="56" src="https://cdn.jsdelivr.net/npm/@intergrav/devins-badges@3/assets/cozy/built-with/additive_vector.svg">
</a>
<br>


<a href="https://www.curseforge.com/minecraft/modpacks/distant-horizons-iris-shaders">
<img alt="curseforge" height="56" src="https://cdn.jsdelivr.net/npm/@intergrav/devins-badges@3/assets/cozy/available/curseforge_vector.svg">
</a>
<a href="https://modrinth.com/modpack/distant-horizons-iris-shaders">
<img alt="modrinth" height="56" src="https://cdn.jsdelivr.net/npm/@intergrav/devins-badges@3/assets/cozy/available/modrinth_vector.svg">
</a>
<a href="https://modrinth.com/modpack/distant-horizons-iris-shaders/gallery">
<img alt="modrinth-gallery" height="56" src="https://cdn.jsdelivr.net/npm/@intergrav/devins-badges@3/assets/cozy/documentation/modrinth-gallery_vector.svg">
</a>
<br>

<picture>
<img alt="fabric" height="56" src="https://cdn.jsdelivr.net/npm/@intergrav/devins-badges@3/assets/cozy/supported/fabric_vector.svg">
</picture>
<picture>
<img alt="neoforge" height="56" src="https://raw.githubusercontent.com/intergrav/devins-badges/8494ec1ac495cfb481dc7e458356325510933eb0/assets/cozy/supported/neoforge_vector.svg">
</picture>
<picture>
<img alt="forge" height="56" src="https://cdn.jsdelivr.net/npm/@intergrav/devins-badges@3/assets/cozy/unsupported/forge_vector.svg">
</picture>
<br>
<br>

The **Iris Distant Horizons Installer** is a simple and user-friendly tool to install the [Distant Horizons - Iris Shaders](https://modrinth.com/mod/distant-horizons-iris-shaders) modpack. This project simplifies the installation process, ensuring that Minecraft players can easily set up and enjoy the feeling of seeing further then 32 chunks.

---
To celebrate the release of Distant Horizons 2.3, we have partnered up with Spark Hosting!  

[![banner](https://github.com/user-attachments/assets/d88729ec-aa1d-4bff-9455-26b2752b84c7)](https://billing.sparkedhost.com/aff.php?aff=2767)
---

### Hey you, yeah you! This information is important regarding memory allocation to Minecraft, so please take the time to read it.
Changing the amount of memory given to Minecraft is always a good idea, especially if using Distant Horizons, so here is the necessary info regarding it.
 * `2G` - Not a good idea  - This will most likely crash your game, don't bother.
  * `4G` - Minimum - Things will stutter slightly, although anything below 256 chunks should be fine.
  * `6G` - Recommended - This is the optimum amount of RAM for Distant Horizons. This should be perfectly fine for playing with no to 20 light mods.
  * `10G` - Careful - This much RAM can sometimes be a bad thing for the Java Garbage Collector. Only use this if you are using a heavy terrain generation mod such as JJThunder To The Max or Big Globe.

`G` refers to `GB` or `Gigabytes` of RAM, we use the term `G` as that is what you must put inside memory allocation tab of the installer or else it will not work!

## Features
- Support for multiple Minecraft versions.
- Integration with [Modrinth](https://modrinth.com/) for fetching modpack updates.
- Sleek and modern graphical user interface (GUI).
- [Soon] Ability to choose a terrain mod upon install

---

## Installation
1. Download the latest release from the [Releases](https://github.com/UltimatePlayer97/iris-distant-horizons-installer/releases) page.
2. Run the installer and follow the on-screen instructions to install the modpack.

### Requirements
1. An internet connection (should be common sense but might as well put it here)
2. A JRE (Java Runtime Envrionment) installed on your machine, if you do not have one installed get one from [here](https://adoptium.net/temurin/releases/?packages=jre)

Note: if the JAR file does not open with Java (example WinRAR, 7zip or Notepad), you may use [Jarfix](https://johann.loefflmann.net/downloads/jarfix.exe) to fix the .jar association on Windows machines.

---

## Horizon Launcher (Cargo CLI)

Horizon Launcher is a Rust reimplementation of Minecraft: Java Edition and **does not run Java mods**. Importing this pack into Horizon puts it on the Modpacks page and writes Horizon's coverage report, but it does not make Iris or Distant Horizons run in Horizon. Use the Java installer above to play the pack in a Java launcher.

The `horizon-cli` crate downloads the same Modrinth `.mrpack`, checks its SHA-512, finds the Horizon launcher and runs `horizon-launcher modpack import` for you. It needs Rust 1.88 or newer.

```bash
cargo run --release -- list
cargo run --release -- import --minecraft 1.21.1
```

By default the newest stable pack is imported. Pick a version with `--minecraft`, `--pack`, or both:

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

`cargo install --path horizon-cli` installs the `iris-dh-horizon` binary.

The launcher is found in this order: `--horizon`, `HORIZON_LAUNCHER`, `PATH`, the Linux desktop entry, then common install folders (including `~/Downloads`). If it cannot be found, the `.mrpack` is still downloaded and can be imported from Horizon's Modpacks page.

Run the checks with:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

---

## Acknowledgements
This project is a fork of the [Additive Installer](https://github.com/skywardmc/additive-installer), created by the SkywardMC team.  
The original installer served as the foundation for this tool, and we greatly appreciate their work on providing a robust and well-rounded codebase.  

The Iris Distant Horizons Installer is licensed under the MIT License, as per the original project.

---

## License
This project is licensed under the [MIT License](LICENSE).  
It includes code derived from the Additive Installer, which is also licensed under the MIT License.

---

## Contributing
Contributions are welcome! Feel free to submit a pull request or open an issue to suggest features or report bugs.

---

## Disclaimer
I am not affliated to Iris Shaders nor Distant Horizons, this is just an installer for fetching [Iris + Distant Horizons Modpack](https://modrinth.com/modpack/distant-horizons-iris-shaders).
