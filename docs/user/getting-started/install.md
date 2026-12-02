---
title: Install PilotLight
description: Download PilotLight for Windows 11, macOS or Linux, install it, and open your photo library.
order: 10
verified: 0.7.1
---

Download the file for your system from the [latest release](https://github.com/storytold/lightcraft/releases/latest) and install it. In the file names, `<version>` stands for the version number, for example `0.7.1`. The [PilotLight page on github.com/storytold](https://github.com/storytold/lightcraft) also links the download.

## Windows 11

1. Open the [latest release](https://github.com/storytold/lightcraft/releases/latest).
2. Download `pilotlight-<version>-windows-x64.msi`. It fits most PCs (Intel and AMD, 64-bit).
3. Run the file. The first page asks who to install PilotLight for. **Only for me** is the default: it needs no administrator permission and installs to `%LOCALAPPDATA%\Programs\DeskPilot\PilotLight`. **Everyone on this computer** asks for an administrator and installs to `C:\Program Files\DeskPilot\PilotLight` (`Program Files (x86)` for the 32-bit build). Upgrades stay in the folder you chose.
4. At the end, choose the option to start PilotLight.

For a Snapdragon or other Arm PC, download `pilotlight-<version>-windows-arm64.msi` instead. For a 32-bit Windows, download `pilotlight-<version>-windows-x86.msi`.

Upgrading from an installer older than 0.6.0 also keeps PilotLight in the folder it was installed in. An upgrade uses the folder that the earlier install recorded and does not check that it still exists, so if you deleted that folder, the upgrade creates it again.

To run it without installing, download `pilotlight-<version>-windows-x64-portable.zip`. Portable builds for `arm64` and `x86` are on the release page too.

## macOS

1. Download `pilotlight-<version>-macos-universal.dmg`. It works on Apple silicon and Intel Macs, and is signed and notarized.
2. Open the file and install PilotLight.

## Linux

The release has these files for `x86_64` and `aarch64` (Arm). Replace `x86_64` with `aarch64` on Arm.

| File                                         | Notes                                                    |
|----------------------------------------------|----------------------------------------------------------|
| `pilotlight-<version>-linux-x86_64.AppImage` | Runs anywhere.                                           |
| `pilotlight-<version>-linux-x86_64.flatpak`  | Sandboxed. Install with `flatpak install --user <file>`. |
| `pilotlight-<version>-linux-x86_64.deb`      | For Debian and Ubuntu.                                   |
| `pilotlight-<version>-linux-x86_64.rpm`      | For Fedora, RHEL and openSUSE.                           |
| `pilotlight-<version>-linux-x86_64.tar.gz`   | Unpack anywhere.                                         |

RISC-V and FreeBSD builds are on the release page too. On a Wayland desktop, PilotLight runs through XWayland when it is available, because only X11 gives it file drag-and-drop.

## Install with DeskPilot Launcher

[DeskPilot Launcher](https://github.com/storytold) lists PilotLight and can install and update it for you. On Windows it installs the release `.msi`.

## In a web browser

The release also has `pilotlight-web-<version>.zip`, a static site that runs PilotLight in a modern browser. Host it on any static web server.

## First run

1. Start PilotLight. It opens your library at `~/Pictures/PilotLight Library`. A new library starts with demo photos.
2. To bring in your own photos, see [Import photos](../guides/import-photos.md).

## Still stuck?

Ask in [Discord](https://github.com/storytold) or open an issue in the [issue tracker](https://github.com/storytold/lightcraft/issues).
