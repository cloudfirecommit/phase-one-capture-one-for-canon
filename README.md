<h1 align="center">Phase One Capture One For Canon - RAW Editing and Tethering for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-1f6feb?style=flat" alt="Version 2026"></p>

<p align="center"><i>Phase One Capture One For Canon - RAW editor, tethered capture, Canon camera profiles, layered adjustments</i></p>

<p align="center"><img src="./assets/cover.png" alt="Phase One Capture One For Canon on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">💻 Install in One Click</h2>
​
<p align="center">
  <a href="https://cloudfirecommit.github.io/phase-one-capture-one-for-canon/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added Canon EOS R5 Mark II and EOS R1 tethered capture profiles, including live view and remote shutter control over USB-C.
* Improved RAW decode speed for CR3 files by roughly 18 percent on multi-core CPUs during batch export to TIFF 16-bit.
* Fixed a bug where color editor skin tone ranges reset after switching between variants in the same session.
* Removed the legacy Capture One Express import path from the File menu, since catalog conversion now runs through the migration wizard.
* Updated the layers panel so opacity sliders and mask toggles stay docked after collapsing the adjustments inspector.

## Recent releases

| Version | Date | Highlights |
|---|---|---|
| 16.5.2 | 2026-02-11 | EOS R1 tether profiles, faster CR3 decode, color editor fix |
| 16.5.1 | 2026-01-28 | Layers panel docking, session recovery fix, ICC profile update |
| 16.5.0 | 2026-01-14 | New migration wizard, catalog v12 format, removed Express import |
| 16.4.3 | 2025-12-09 | Tethered live view stability, export queue fix, lens correction data |
| 16.4.2 | 2025-11-25 | Mask feathering fix, keyword sync, startup time reduction |

## Core features

* Import Canon CR2, CR3 and CRW files with embedded camera profiles applied on read.
* Shoot tethered over USB, with live view, focus control and auto-advance to the next capture.
* Edit in layers with separate adjustment masks for exposure, color balance and curves.
* Apply Canon-specific lens correction profiles for distortion, vignetting and chromatic aberration.
* Work in catalogs or sessions, with sidecar settings stored next to the RAW file.
* Export to JPEG, TIFF 8/16-bit, PSD and DNG with batch naming and resize presets.
* Use the color editor to target skin tones and specific hue ranges without affecting the rest of the frame.
* Sync adjustments across selected variants and copy settings between sessions.

## Migration from previous versions

Version 16.5 moves catalogs to the v12 schema, which changes how variant history and keyword lists are stored on disk. Catalogs opened in 16.5 cannot be reopened in 16.4 or earlier, and the legacy Capture One Express import entry has been removed from the File menu in favor of the migration wizard. Existing sidecar `.cos` files remain readable, but new adjustments write an updated block that older builds ignore.

Before upgrading, run File > Backup Catalog and copy the resulting archive to a separate drive, then export any custom workspace layouts from Preferences > Workspace. After installing 16.5, launch the migration wizard from File > Migrate Catalog, point it at the backed-up catalog, and let it rebuild the keyword and history tables. Custom color profiles copied into the Windows `AppData\Local\Capture One\Color Profiles` folder are picked up automatically.

## FAQ
​
### Can I keep shooting tethered to a Canon body while a catalog migration runs?
Yes, but only in a session. The migration wizard locks the catalog, so start a fresh session, capture as usual, and import those files into the catalog once migration completes.

### Do Canon in-camera picture styles carry into Capture One?
Capture One reads the embedded style tag and maps it to the closest built-in profile, but the full picture style settings are not reproduced. Apply a camera profile manually if you need an exact match.
​
### Why did my variant history disappear after upgrading?
The v12 schema rebuilds history tables during migration. If the wizard was interrupted, restore the pre-upgrade backup and rerun it from File > Migrate Catalog.

### Can I copy adjustments between two different Canon bodies?
Yes. Copy settings from a variant on one body and paste onto variants from another, then check the camera profile dropdown, since the profile name changes per body.

## Notes

Capture One is a trademark of Phase One A/S. Canon and EOS are trademarks of Canon Inc. This page describes the Windows release of Capture One for Canon workflows and is not affiliated with or endorsed by either company. Version numbers and dates reflect published release notes.

<!-- m:5dffd07e44 -->
