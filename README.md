<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/brand/lobby-suite-logo-dark.png">
    <img alt="Lobby Suite, by Soflution" src="docs/brand/lobby-suite-logo.png" width="640">
  </picture>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/brand/lobby-suite-one-dark.png">
    <img alt="1, the suite" src="docs/brand/lobby-suite-one.png" width="360">
  </picture>
</p>

<h1 align="center">Lobby Suite</h1>

<p align="center">
  One hub for the suite. Install, update and open every app from a single native window,<br>
  or from the menu bar. By Soflution.
</p>

<p align="center">
  The 1 above is the suite itself: one place, not a chart position and not a download claim.
</p>

<p align="center">
  <img alt="GitHub downloads for Soflutionltd/craft-launcher" src="https://img.shields.io/github/downloads/Soflutionltd/craft-launcher/total?style=flat-square&label=downloads">
  <img alt="Version 0.20.8" src="https://img.shields.io/badge/version-0.20.8-101014?style=flat-square">
  <img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-3a3a3a?style=flat-square">
</p>

<p align="center">
  The downloads badge reads GitHub's own count for this repository. It is not a number we typed in.
</p>

## Install Lobby Suite 0.20.8

This release publishes one macOS disk image. It is a universal build: the same file runs on Apple silicon and on Intel. There is no separate Intel installer and no separate Apple silicon installer.

<p align="center">
  <a href="https://github.com/Soflutionltd/craft-launcher/releases/download/v0.20.8/artcraft-launcher-0.20.8-macos-universal.dmg"><img alt="Install Lobby Suite 0.20.8 for Mac Apple Silicon" src="https://img.shields.io/badge/Mac_Apple_Silicon-Install_0.20.8-101014?style=for-the-badge"></a>
  &nbsp;
  <a href="https://github.com/Soflutionltd/craft-launcher/releases/download/v0.20.8/artcraft-launcher-0.20.8-macos-universal.dmg"><img alt="Install Lobby Suite 0.20.8 for Mac Intel" src="https://img.shields.io/badge/Mac_Intel-Install_0.20.8-101014?style=for-the-badge"></a>
</p>

<p align="center">
  <img alt="Windows is not published yet" src="https://img.shields.io/badge/Windows-not_published_yet-8e8e93?style=for-the-badge">
  &nbsp;
  <img alt="Linux is not published yet" src="https://img.shields.io/badge/Linux-not_published_yet-8e8e93?style=for-the-badge">
</p>

Windows is not published yet. Linux is not published yet. Those two marks are not links.

| Platform | This release |
|---|---|
| Mac, Apple silicon | [artcraft-launcher-0.20.8-macos-universal.dmg](https://github.com/Soflutionltd/craft-launcher/releases/download/v0.20.8/artcraft-launcher-0.20.8-macos-universal.dmg), version 0.20.8 |
| Mac, Intel | The same universal disk image, version 0.20.8 |
| Windows | Not published yet |
| Linux | Not published yet |

The file is signed with Developer ID Application: Soflution ltd, team `TB8CC687M3`, then notarized and stapled. On the disk, the app is still named `ArtCraft Launcher.app`, so an existing install keeps its path. The name in the menu, the window and `CFBundleDisplayName` is Lobby Suite.

Open the disk image and drag the app to Applications, or use the copy already installed from this build. `SHA256SUMS.txt` on the [release](https://github.com/Soflutionltd/craft-launcher/releases/tag/v0.20.8) is the checksum list for the files that are actually attached.

Lobby Suite keeps itself current from `Soflutionltd/craft-launcher`. It looks for `artcraft-launcher-<version>-macos-universal.dmg` and only replaces itself with a build signed by team `TB8CC687M3`.

## The suite, as the hub shows it

The picture below is the installed app on this Mac, in French, not a mock. It shows the top of the grid: each card has the program's icon, its name, and the version the hub is showing. The table under it names every app.

<p align="center">
  <img src="docs/screenshots/lobby-suite-grid.png" alt="Lobby Suite on macOS: the grid of suite apps, each with its icon, name and version" width="900">
</p>

Stable versions below are the ones in the hub catalog generated on 7 December 2026. The grid is the live view. Where the catalog has no stable release, the table says so instead of inventing a number.

| App | What it is | Stable version in the catalog |
|---|---|---|
| PhotoCraft | Image editing | 0.24.3 |
| VectorCraft | Vector illustration | 0.25.3 |
| FilmCraft | Video editing, color and sound | 0.21.1 |
| LightCraft | Photo library and raw development | 0.22.0 |
| PdfCraft | Reading, organizing and protecting PDFs | 0.23.2 |
| EffectCraft | Motion graphics and visual effects | 0.26.0 |
| AniCraft | 2D vector animation | 0.3.0 |
| DesignCraft | Page layout and publishing | 0.22.0 |
| FigCraft | Interface design and prototyping | 0.20.0 |
| WordCraft | Writing and document design | 0.20.2 |
| SoundCraft | Recording, editing and mixing audio | 0.21.0 |
| DeckCraft | Presentations and slide shows | 0.20.0 |
| CADCraft | Computer-aided design and drafting | 0.21.0 |
| GridCraft | Spreadsheets and data | 0.20.0 |
| TextureCraft | 3D texture painting | 0.7.1 |
| MaterialCraft | Procedural material design | 0.5.0 |
| Craft Anything | Find out how any software works, then craft your own | 0.6.1 |
| StencilCraft | Vinyl, stencil and laser cut studio | No stable release in that catalog |
| LoopCraft | Pattern-based music workstation | No stable release in that catalog |
| SolidCraft | Parametric 3D CAD, community app | 0.57.0 |
| MailCraft | Mail, calendar and contacts, community app | 0.16.0 |
| NoteCraft | Notes, notebooks and canvas pages, community app | No stable release in that catalog |
| Courly | Mail and calendar, by Soflution | 0.2.26, as shown in the installed hub. This release does not publish a Courly installer |

Courly is compiled into this build of the hub. It is not part of the signed upstream catalog. Do not treat a missing Courly file on this release as a broken link: there is no Courly download here.

## What the hub does

Lobby Suite is a small native app. It lists the suite, shows what is already on the computer, installs the build that matches the operating system and the processor, and says when an update is out. The interface is Rust and egui. There is no Electron shell and no web view in the desktop app.

The Fonts page browses font collections and installs faces into the store the apps read. Font files download only after you allow that in Settings or confirm an install.

A web build of the catalog exists in the source tree. This release does not publish that web archive.

The hub writes its log to `logs/artcraft-launcher.log` under `~/Library/Application Support/ArtCraft Launcher` on macOS. `RUST_LOG` changes what it records.

## Where the apps go

The hub installs each app with that app's own release package:

| System | Where | How |
|---|---|---|
| macOS | `/Applications/<App>.app` | Copied from the signed, notarized release disk image |
| Windows | The app's own installer location | Only when that app publishes a Windows package. Lobby Suite itself has no Windows build in this release |
| Linux | The app's own package | Only when that app publishes a Linux package. Lobby Suite itself has no Linux build in this release |

Every download is checked against the published SHA-256 before it is installed. A running app is not replaced.

## Build from source

You need a recent stable Rust. This tree is the Soflution line. `main` on this repository is kept in step with the upstream project and is not the branch that carries this presentation.

```sh
git clone https://github.com/Soflutionltd/craft-launcher
cd craft-launcher
git switch soflution/menu-bar-stays
cargo run --release -p artcraft-launcher
```

The macOS release artifact is built with `packaging/macos/package.sh`. The file it writes is `artcraft-launcher-<version>-macos-universal.dmg` when both Apple silicon and Intel targets are installed. Signing for a Soflution build uses Developer ID Application: Soflution ltd, team `TB8CC687M3`.

## Mark and license

The program is dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. Required notices are in [NOTICE](NOTICE).

The Lobby Suite monogram on this page, the letter L and the words Lobby Suite and by Soflution, is the mark of this build. It is not the upstream A.

This program is based on ArtCraft Launcher by the ArtCraft team. The ArtCraft name and the A mark remain trademarks of the ArtCraft team. They are not the logo of Lobby Suite, and this page does not use them as one. Their terms are in [`docs/brand/LICENSE-brand.txt`](docs/brand/LICENSE-brand.txt).

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/brand/lobby-suite-mark-inverse.png">
    <img alt="Lobby Suite monogram" src="docs/brand/lobby-suite-mark.png" width="96">
  </picture>
  <br>
  <sub>Lobby Suite, by Soflution.</sub>
</p>
