<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/brand/hero-dark.png">
    <img alt="Lobby Suite by Soflution: One hub for the entire suite" src="docs/brand/hero-light.png" width="100%">
  </picture>
</p>

<p align="center">
  <a href="https://github.com/Soflutionltd/lobbysuite/releases/tag/v0.20.9"><img alt="Version 0.20.9" src="https://img.shields.io/badge/release-v0.20.9-2563eb?style=flat-square&labelColor=0f172a"></a>
  <a href="https://github.com/Soflutionltd/lobbysuite/releases"><img alt="GitHub Downloads" src="https://img.shields.io/github/downloads/Soflutionltd/lobbysuite/total?style=flat-square&label=downloads&color=059669&labelColor=0f172a"></a>
  <img alt="macOS Universal" src="https://img.shields.io/badge/macOS-Apple%20Silicon%20%2B%20Intel-1e293b?style=flat-square&labelColor=0f172a">
  <img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-1e293b?style=flat-square&labelColor=0f172a">
  <a href="LICENSE-MIT"><img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT_OR_Apache--2.0-334155?style=flat-square&labelColor=0f172a"></a>
</p>

<p align="center">
  <strong>One native hub for 24 creative and productivity apps.</strong><br>
  Install, update, and open the entire suite from a single Rust window or straight from your macOS menu bar.<br>
  Built and maintained by <a href="https://soflution.com">Soflution</a>.
</p>

---

## Download Lobby Suite `v0.20.9`

Release [`v0.20.9`](https://github.com/Soflutionltd/lobbysuite/releases/tag/v0.20.9) ships a **macOS Universal** disk image (`44.8 MB`) that runs natively on both Apple Silicon and Intel Macs, plus a **Windows x64** MSI installer (`18.6 MB`) and portable archive (`22.9 MB`). Linux installers are not published yet.

<p align="center">
  <a href="https://github.com/Soflutionltd/lobbysuite/releases/download/v0.20.9/artcraft-launcher-0.20.9-macos-universal.dmg"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/brand/download-macos-apple-silicon-dark.png"><img alt="Download Lobby Suite v0.20.9 for macOS Apple Silicon (Universal DMG)" src="docs/brand/download-macos-apple-silicon-light.png" width="380"></picture></a>
  <a href="https://github.com/Soflutionltd/lobbysuite/releases/download/v0.20.9/artcraft-launcher-0.20.9-macos-universal.dmg"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/brand/download-macos-intel-dark.png"><img alt="Download Lobby Suite v0.20.9 for macOS Intel (Universal DMG)" src="docs/brand/download-macos-intel-light.png" width="380"></picture></a>
  <br>
  <a href="https://github.com/Soflutionltd/lobbysuite/releases/download/v0.20.9/artcraft-launcher-0.20.9-windows-x64.msi"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/brand/download-windows-dark.png"><img alt="Download Lobby Suite v0.20.9 for Windows x64 (MSI)" src="docs/brand/download-windows-light.png" width="380"></picture></a>
  <picture><source media="(prefers-color-scheme: dark)" srcset="docs/brand/download-linux-dark.png"><img alt="Linux build is not published yet" src="docs/brand/download-linux-light.png" width="380"></picture>
</p>

| Platform | Release `v0.20.9` | Status |
| :--- | :--- | :--- |
| **macOS Apple Silicon** (ARM64) | [`artcraft-launcher-0.20.9-macos-universal.dmg`](https://github.com/Soflutionltd/lobbysuite/releases/download/v0.20.9/artcraft-launcher-0.20.9-macos-universal.dmg) | Available · Signed & notarized |
| **macOS Intel** (`x86_64`) | Same universal disk image (`artcraft-launcher-0.20.9-macos-universal.dmg`) | Available · Signed & notarized |
| **Windows** (`x64`) | [`artcraft-launcher-0.20.9-windows-x64.msi`](https://github.com/Soflutionltd/lobbysuite/releases/download/v0.20.9/artcraft-launcher-0.20.9-windows-x64.msi) or [portable `.zip`](https://github.com/Soflutionltd/lobbysuite/releases/download/v0.20.9/artcraft-launcher-0.20.9-windows-x64-portable.zip) | Available · Not code-signed yet |
| **Windows** (`ARM64`) | Not published yet | Build from source |
| **Linux** (`AppImage` / `DEB` / `RPM` / `Flatpak`) | Not published yet | Build from source |

> **macOS installation note:** Open the disk image and drag the app into `/Applications`. On disk, the bundle keeps the filename `ArtCraft Launcher.app` so existing installs upgrade in place without breaking paths; in the menu bar, window chrome, and `CFBundleDisplayName`, the app presents itself as **Lobby Suite**. Every macOS release is signed with `Developer ID Application: Soflution ltd` (team `TB8CC687M3`), notarized, and stapled by Apple.

> **Windows installation note:** The Windows build does not carry a code-signing certificate yet, so SmartScreen may show an "unknown publisher" warning. Check the file against the [SHA-256 digests](#security--sha-256-verification) below before running it.

---

## Why Lobby Suite

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/brand/features-dark.png">
    <img alt="Lobby Suite core capabilities: 30s Live Update Polling, Persistent Menu Bar, Per-App AI MCP Gateway, Signed and Notarized" src="docs/brand/features-light.png" width="100%">
  </picture>
</p>

- **Native Rust & egui desktop app** with zero Electron shell and zero web view. Fast startup, low memory footprint, system typography, and automatic light/dark appearance matching macOS.
- **Live 30-second update feed** polling the Ed25519-signed catalog and GitHub releases automatically. Downloads are verified against their published SHA-256 checksums before installation, and a running app is never overwritten.
- **Persistent macOS menu bar presence**: closing the window or pressing `Cmd+Q` hides the hub while keeping Lobby Suite alive in the menu bar for instant access, update checks, and quick links. Quit completely from the menu bar icon when needed.
- **Unified AI MCP Gateway with per-app switches**: configure Claude Desktop, Claude Code, Cursor, or LM Studio once through a single stdio entry (`craft-ai-mcp --stdio`). Toggle each installed app individually and tighten permissions between **Full** and **Read-only** access, with live allow-list reloads that never touch other entries in your AI client config.
- **Built-in Fonts browser**: browse font collections and install faces directly into the shared store read by suite apps. Font files only download after you enable downloads in Settings or confirm an install.
- **Team-pinned self-updates**: Lobby Suite updates itself exclusively from [`Soflutionltd/lobbysuite`](https://github.com/Soflutionltd/lobbysuite) and refuses any binary not signed by Apple Developer team `TB8CC687M3`.

---

## Interface & Menu Bar Experience

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/brand/hub-showcase-dark.png">
    <img alt="Lobby Suite desktop interface, macOS menu bar agent, and Per-App MCP Gateway controls" src="docs/brand/hub-showcase-light.png" width="100%">
  </picture>
</p>

---

## The Complete Suite (24 Apps)

Lobby Suite tracks **24 native apps** in one place: **Courly**, **LocalVault** and **Glintmotion** (by Soflution) alongside **19 official suite apps** and **2 community apps** from the signed catalog. Versions below were checked on `11 December 2026`; the hub always shows the current ones. Apps that do not yet have a stable release are marked honestly instead of inventing version numbers.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/brand/suite-apps-dark.png">
    <img alt="All 24 apps in Lobby Suite with their icons, descriptions, and latest stable versions" src="docs/brand/suite-apps-light.png" width="100%">
  </picture>
</p>

<details>
<summary><strong>View full catalog table with repository links and publisher details (24 apps)</strong></summary>

<br>

| App | Description | Origin | Stable Version | Repository |
| :--- | :--- | :--- | :--- | :--- |
| **Courly** | Mail and calendar | Soflution | `0.2.26` | [`Soflutionltd/courly`](https://github.com/Soflutionltd/courly) |
| **LocalVault** | Password manager | Soflution | `0.1.11` | [`Soflutionltd/localvault`](https://github.com/Soflutionltd/localvault) |
| **Glintmotion** | Motion design studio | Soflution | `0.2.0` | [`Soflutionltd/glintmotion`](https://github.com/Soflutionltd/glintmotion) |
| **PhotoPilot** | Image editing | Official | `0.24.6` | [`storytold/photocraft`](https://github.com/storytold/photocraft) |
| **Vector Lobby** | Vector illustration | Official | `0.25.3` | [`storytold/vectorcraft`](https://github.com/storytold/vectorcraft) |
| **Film Lobby** | Video editing, color and sound | Official | `0.21.1` | [`storytold/filmcraft`](https://github.com/storytold/filmcraft) |
| **PhotoLight Lobby** | Photo library and raw development | Official | `0.22.0` | [`storytold/lightcraft`](https://github.com/storytold/lightcraft) |
| **PDF Lobby** | Reading, organizing and protecting PDFs | Official | `0.23.2` | [`storytold/pdfcraft`](https://github.com/storytold/pdfcraft) |
| **Effect Lobby** | Motion graphics and visual effects | Official | `0.26.0` | [`storytold/effectcraft`](https://github.com/storytold/effectcraft) |
| **Ani Lobby** | 2D vector animation | Official | `0.3.0` | [`storytold/anicraft`](https://github.com/storytold/anicraft) |
| **Design Lobby** | Page layout and publishing | Official | `0.22.0` | [`storytold/designcraft`](https://github.com/storytold/designcraft) |
| **Fig Lobby** | Interface design and prototyping | Official | `0.20.0` | [`storytold/figcraft`](https://github.com/storytold/figcraft) |
| **Word Lobby** | Writing and document design | Official | `0.21.0` | [`storytold/wordcraft`](https://github.com/storytold/wordcraft) |
| **Sound Lobby** | Recording, editing and mixing audio | Official | `0.21.0` | [`storytold/soundcraft`](https://github.com/storytold/soundcraft) |
| **Deck Lobby** | Presentations and slide shows | Official | `0.20.0` | [`storytold/deckcraft`](https://github.com/storytold/deckcraft) |
| **CAD Lobby** | Computer-aided design and drafting | Official | `0.21.0` | [`storytold/cadcraft`](https://github.com/storytold/cadcraft) |
| **Grid Lobby** | Spreadsheets and data | Official | `0.20.0` | [`storytold/gridcraft`](https://github.com/storytold/gridcraft) |
| **Texture Lobby** | 3D texture painting | Official | `0.7.3` | [`storytold/texturecraft`](https://github.com/storytold/texturecraft) |
| **Material Lobby** | Procedural material design | Official | `0.5.0` | [`storytold/materialcraft`](https://github.com/storytold/materialcraft) |
| **Lobby Anything** | Find out how any software works, then craft your own | Official | `0.7.0` | [`storytold/craft-anything`](https://github.com/storytold/craft-anything) |
| **Solid Lobby** | Parametric 3D CAD | Community (Tangency Labs) | `0.61.0` | [`tangency-labs/solidcraft`](https://github.com/tangency-labs/solidcraft) |
| **Note Lobby** | Notes, notebooks and canvas pages | Community (AlienTech) | `0.0.33` | [`AlienTechSoftware/notecraft`](https://github.com/AlienTechSoftware/notecraft) |
| **Stencil Lobby** | Vinyl, stencil and laser cut studio | Official | No stable release yet | [`storytold/stencilcraft`](https://github.com/storytold/stencilcraft) |
| **Loop Lobby** | Pattern-based music workstation | Official | No stable release yet | [`storytold/loopcraft`](https://github.com/storytold/loopcraft) |

</details>

---

## Security & SHA-256 Verification

Every release asset is published alongside [`SHA256SUMS.txt`](https://github.com/Soflutionltd/lobbysuite/releases/download/v0.20.9/SHA256SUMS.txt). Verify your download locally before opening it:

```sh
# macOS
shasum -a 256 artcraft-launcher-0.20.9-macos-universal.dmg
```

```powershell
# Windows
Get-FileHash artcraft-launcher-0.20.9-windows-x64.msi -Algorithm SHA256
```

Expected digests for `v0.20.9`:

```text
4bb168c13ed1b8349173193d3febc955d51cb2f90d4963a431384d4875cc576c  artcraft-launcher-0.20.9-macos-universal.dmg
aaea02c258c5dc1265bea8e35ce9b8b4ef850eeac87f89c7bffc20c18e098fb6  artcraft-launcher-0.20.9-windows-x64.msi
639cb4e459cad2cd3e2582365bf621436bd80e4d5c937e99347ac11107acd42b  artcraft-launcher-0.20.9-windows-x64-portable.zip
```

### Install Locations & Diagnostics

| System | App Install Location | Behavior |
| :--- | :--- | :--- |
| **macOS** | `/Applications/<App>.app` | Verified SHA-256 and Apple Developer ID signature before copying |
| **Windows** | App's own MSI / installer location | Verified SHA-256 before the app's own installer runs |
| **Linux** | App's own package (`AppImage`, `DEB`, `RPM`, `Flatpak`) | Available when building from source; no Linux launcher binary in `v0.20.9` |

On macOS, logs are written to `~/Library/Application Support/ArtCraft Launcher/logs/artcraft-launcher.log`. Set `RUST_LOG` to adjust verbosity.

---

## Build from Source

Requires a recent stable Rust toolchain (edition 2024, MSRV `1.95`). The Soflution line lives on `soflution/menu-bar-stays` (`main` tracks upstream).

```sh
git clone https://github.com/Soflutionltd/lobbysuite.git
cd lobbysuite
git switch soflution/menu-bar-stays
cargo run --release -p artcraft-launcher
```

To package a macOS Universal disk image (requires both `aarch64-apple-darwin` and `x86_64-apple-darwin` targets):

```sh
packaging/macos/package.sh
```

Soflution release builds are signed with `Developer ID Application: Soflution ltd` (team `TB8CC687M3`).

---

## License & Attribution

Lobby Suite is dual-licensed under the [MIT License](LICENSE-MIT) or the [Apache License, Version 2.0](LICENSE-APACHE), at your option. Third-party notices are listed in [NOTICE](NOTICE).

The **Lobby Suite** name, the geometric **L** monogram in `docs/brand/lobby-suite-mark.*`, and the visual presentation in this repository are trademarks and brand assets of **Soflution**. This distribution is derived from the open-source upstream launcher project; upstream marks remain the property of their respective owners (see [`docs/brand/LICENSE-brand.txt`](docs/brand/LICENSE-brand.txt)) and are not used as Lobby Suite branding.

---

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/brand/lobby-suite-mark.png">
    <img alt="Lobby Suite monogram" src="docs/brand/lobby-suite-mark.png" width="56">
  </picture>
  <br><br>
  <strong>Lobby Suite</strong> · by <strong>Soflution</strong><br>
  <a href="https://soflution.com">soflution.com</a> &nbsp;·&nbsp; <a href="https://github.com/Soflutionltd">GitHub</a> &nbsp;·&nbsp; <a href="https://x.com/Soflutionltd">X</a>
</p>
