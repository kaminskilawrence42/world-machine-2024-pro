<h1 align="center">World Machine 2024 Pro - Terrain Generation and Erosion Suite on Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-3fb950?style=flat&labelColor=1f2328" alt="Release v1.0"></p>

<p align="center"><i>World Machine 2024 Pro - terrain generation, erosion simulation, node-based terrain, procedural texture export</i></p>

<p align="center"><img src="./assets/cover.png" alt="World Machine 2024 Pro on Windows, reference page banner" width="100%"></p>

<h2 align="center">Setup Assistant</h2>

<p align="center">
  <a href="https://kaminskilawrence42.github.io/world-machine-2024-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added GPU-accelerated thermal erosion to the Erosion device, cutting multi-scale simulation time on 4K builds by roughly 40 percent.
* Fixed a crash in the Build tab when a heightfield output exceeded 16384 x 16384 pixels on systems with 32 GB of RAM or less.
* Improved the node graph editor with adjustable snapping and a reorganized right-click context menu that groups devices by category.
* Added native export of 16-bit TIFF heightmaps alongside the existing R16, PNG and EXR writers.
* Removed the legacy 32-bit device plug-in loader, so only 64-bit plug-ins now load at startup.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2024.4.2 | 2026-02-11 | GPU thermal erosion, 16-bit TIFF export, graph snapping |
| 2024.4.1 | 2026-01-20 | Crash fix on large heightfields, 32-bit loader removed |
| 2024.4.0 | 2025-12-09 | Multi-scale erosion rework, revised context menus |
| 2024.3.3 | 2025-10-28 | EXR color profile fix, faster device previews |
| 2024.3.2 | 2025-09-16 | Node search filter, reduced memory use on large projects |
​
## Core features

* Build terrains from a node graph of generators, combiners, filters and selectors with live previews.
* Run multi-scale erosion simulation for hydraulic, thermal and deposition passes.
* Define output extents and resolution per output device, from 512 x 512 up to 16384 x 16384.
* Export heightmaps, color maps and splat maps as R16, PNG, TIFF, EXR and OBJ.
* Drive erosion and scattering with procedural masks and flow-based selectors.
* Import external heightmaps in R16 and raw formats as a terrain source.
* Batch build multiple output devices in one pass from the Build tab.
* Save and reuse device groups as project presets across scenes.

## Migration from previous versions

Version 2024 changes the heightfield output pipeline, so projects saved under 2023 open with output devices set to the new multi-scale erosion defaults. The 32-bit device plug-in loader is gone, and legacy plug-ins must be replaced with their 64-bit builds before the project will compile. Project files now default to the `.wmp` format and the previous `.tmd` reader remains available on a read-only basis.

Upgrade by installing 2024 Pro over the existing 2023 installation, then opening each project and confirming its output extents. Before upgrading, copy the folder at `%APPDATA%\World Machine` to a separate backup location, because device presets and the plug-in list are rewritten in place during the first launch.

## FAQ

### Can I open a project saved under World Machine 2023?

Yes. Open the `.tmd` file and it loads in read-only mode; save it once as `.wmp` to keep editing, and review any output devices that used the old erosion defaults.

### Where are my device presets stored after upgrading?
​
Presets live under `%APPDATA%\World Machine\Presets`. The first launch after upgrade rewrites this folder, so restore from your backup copy if you customized any groups.
​
### How long does a multi-scale erosion pass take at 4K?

Build time depends on pass count and mask complexity. With GPU thermal erosion enabled, a 4096 x 4096 build with three erosion passes typically completes in a few minutes on a mid-range discrete GPU.

### Can I run builds without the node graph open?

Yes. The Build tab runs the full device graph and writes every enabled output device to disk, so a project can be built headlessly from a saved `.wmp` file.

## Notes

World Machine is a trademark of QuadSpinner. Windows is a trademark of Microsoft Corporation. This page documents release history for World Machine 2024 Pro; current files are distributed by the vendor.

<!-- m:5682baac93 -->
