<h1 align="center">Chaos V Ray 7 For 3ds Max - GPU Rendering and Denoising on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-7c3aed?style=flat&labelColor=161b22" alt="Version 2026.1"></p>

<p align="center"><i>Chaos V Ray 7 For 3ds Max - V Ray GPU renderer, adaptive sampling, denoiser, 3ds Max plugin</i></p>

<p align="center"><img src="./assets/cover.png" alt="Chaos V Ray 7 For 3ds Max on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">🔧 PowerShell Setup Button</h2>
​
<p align="center">
  <a href="https://sameer-price197.github.io/chaos-v-ray-7-for-3ds-max/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added OptiX denoising for the V Ray GPU renderer, selectable from the Render Setup > Denoiser rollout without restarting 3ds Max.
* Fixed a crash when opening scenes saved with V Ray 6 proxies while V Ray Fur was enabled in the same scene.
* Improved adaptive sampling convergence on interiors lit by V Ray Sun and Sky, cutting noise cleanup time on typical frames.
* Removed the legacy V Ray RT toolbar entry; GPU rendering is now reached only through the V Ray GPU engine selector.
* Updated the bundled V Ray Material Library to use 3ds Max 2025 native physical material slots and refreshed the proxy preview shading.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 7.10.2 | 2026-02-18 | OptiX denoiser option, proxy crash fix, faster adaptive sampling |
| 7.10.1 | 2026-01-29 | Fur proxy stability, material library refresh, UI cleanup |
| 7.10.0 | 2026-01-08 | GPU engine selector, V Ray Sky model update, licensing module |
| 6.20.4 | 2025-12-11 | Scene converter fixes, IPR responsiveness, proxy export speed |
| 6.20.3 | 2025-11-20 | Color management fix, VFB history panel, denoiser presets |

## Core features

* GPU-accelerated rendering through the V Ray GPU engine with CPU fallback per scene.
* Denoising via the V Ray Denoiser and OptiX denoiser options in Render Setup.
* Adaptive sampling controls for noise threshold and minimum, maximum subdivs.
* V Ray Proxy export and import for heavy geometry, including animated proxies.
* V Ray Material and V Ray Fur integration with 3ds Max material and modifier stacks.
* Light cache and Irradiance Map workflows for CPU renders, plus GPU light cache on supported cards.
* V Ray Frame Buffer with history panel, color correction layers, and render stamp.
* Color management through 3ds Max OCIO and legacy gamma setups.

## Migration from previous versions

Version 7 changes how GPU rendering is selected: the separate V Ray RT renderer entry is gone, and GPU rendering now lives inside the V Ray renderer as the V Ray GPU engine. Scenes saved in version 6 open normally, including proxies and fur, but any 3ds Max render preset that pointed at V Ray RT must be recreated. The V Ray RT toolbar and its shortcut are removed from the 3ds Max customization files. Material and proxy file formats are unchanged from version 6, so asset libraries do not need conversion.

Before upgrading, back up your 3ds Max user folders (`%LOCALAPPDATA%\Autodesk\3dsMax\<version>\ENU` and `%APPDATA%\Autodesk\3dsMax\<version>\ENU`) and export your V Ray settings from the V Ray menu to a `.vrsettings` file. Install version 7 over the existing plugin, then use the V Ray menu's import option to load the saved `.vrsettings` file so render settings and engine defaults carry over. Recreate any V Ray RT presets manually as V Ray GPU presets.
​
## FAQ

### Why does the V Ray GPU engine not appear in the renderer dropdown?

The GPU engine is a sub option of the V Ray renderer rather than a separate renderer entry. Pick V Ray in Assign Renderer, then set the engine to GPU in the Render Setup rollout. If the option is greyed out, confirm your GPU driver meets the minimum version listed by Chaos for version 7.

### Do scenes saved in version 6 still open after upgrading?

Yes. V Ray 7 reads version 6 scenes, proxies, and fur files without conversion. The only exception is scenes that relied on V Ray RT presets, which need to be rebuilt as V Ray GPU presets because the RT renderer entry was removed.

### Can I run CPU and GPU renders from the same scene?

Yes. The engine setting lives in Render Setup, so you can switch between CPU and GPU per scene or per preset. Adaptive sampling and the denoiser settings are shared, while GPU specific options such as GPU light cache apply only when the GPU engine is active.

### Where did the V Ray RT toolbar go?

It was removed in version 7.0.0. GPU rendering is now reached by setting the engine to GPU in Render Setup and running a normal render or IPR session. Custom toolbar layouts referencing V Ray RT need those buttons removed or reassigned.

## Notes

Chaos, V Ray, and 3ds Max are trademarks of their respective owners. Version numbers, dates, and feature details listed here are provided for reference and may differ from the official release notes published by the vendor.

<!-- m:541ff99765 -->
