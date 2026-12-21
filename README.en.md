![VODKA Boreal](docs/boreal.svg)

[Español — Primer arranque](README.md) · **English** · [v1.0.0-pre.1 (Preview)](https://github.com/venezuela412/VODKA-Boreal/releases/tag/v1.0.0-pre.1)

VODKA Boreal is a launcher optimized for Windows handheld PCs with AMD Radeon graphics. It includes Xbox Series X presets for 1080p and 1200p. On the ONEXFLY Apex with Radeon 8060S graphics, a fresh install defaults to **1080p at 45 FPS**.

**[Windows x64 installer (.exe)](https://github.com/venezuela412/VODKA-Boreal/releases/download/v1.0.0-pre.1/VODKA-Boreal-Setup.exe)** · [Portable ZIP](https://github.com/venezuela412/VODKA-Boreal/releases/download/v1.0.0-pre.1/VODKA-Boreal-Win64.zip) · [All releases](https://github.com/venezuela412/VODKA-Boreal/releases)

## Quick start

You need your own Xbox Series copy of the game, [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) and an internet connection to install any missing components.

1. Run `VODKA-Boreal-Setup.exe` and open **VODKA Boreal** from the Start menu. For the portable version, extract the entire ZIP and run `vodka-launcher.exe`.
2. Select the game folder containing `MicrosoftGame.config`. If asked for the core, select `vodka.exe` in the Boreal folder.
3. Go to **Settings → Graphics → Graphics Quality Preset**. Choose **1080p · 45 FPS** for a 16:9 screen or **1200p · 45 FPS** for a 16:10 screen.
4. Click the arrow next to **Play** and select **Prepare & play**. Let shader preparation finish. On later launches, click **Play**.

To switch the launcher to English, go to **Ajustes → Lanzador → Apariencia → Idioma del lanzador** and select **English**.

## Choosing a preset

| Display | Start here | To try 60 FPS |
|---|---|---|
| 1920 × 1080 (16:9) | 1080p · 45 FPS | 1080p · 60 FPS |
| 1920 × 1200 (16:10) | 1200p · 45 FPS | 1200p · 60 FPS |

All four presets request native resolution with **TAA 1:1** and turn off frame generation. The 60 FPS presets reduce draw distance, traffic and pedestrian density. If the game cannot apply the 16:10 mode, it may fall back to 1080p.

**45 and 60 FPS are frame rate caps.** Sustained performance on the Radeon 8060S has yet to be measured. To compare presets, play through the same area at the same power limit. Boreal leaves the device's TDP unchanged.

To verify the console profile, look for `console        Xbox Series X` in the game log. The [Apex guide](AMD-PORTATIL.md) covers frame time measurements and resolution fallback in Spanish.

## Requirements and updates

- Windows x64, an x86-64-v3 CPU with AVX2 and a GPU that supports Direct3D 12, Shader Model 6.6, mesh shaders and hardware ray tracing.
- The launcher checks for AMD Adrenalin 26.11.2 or later.
- This preview is unsigned. Setup installs to `%LOCALAPPDATA%\VODKA Boreal` and adds Start menu and desktop shortcuts.
- Updates are manual. If you already use RDNA, back up your saves and settings before installing. The two launchers may share the same data.

[Tests and known issues (ES)](VALIDACION.md) · [PowerShell (ES)](AMD-PORTATIL.md#powershell) · [Build guide (ES)](COMPILAR.md) · [Changelog](CHANGELOG.md) · [Report a bug](https://github.com/venezuela412/VODKA-Boreal/issues/new?template=bug_report.yml)

## Credits and license

Boreal is based on [VGLALALA/vodka-rdna](https://github.com/VGLALALA/vodka-rdna/tree/d1d41b3c473be35acbacfb80e9831b65f4d375f6), a fork of [skuza's VODKA](https://github.com/skuza-oss/vodka) built on larp. Boreal is distributed under the [GNU GPL v3 or later](LICENSE). See the [original credits](README-RDNA.md#license-and-credits) and the licenses for third-party components.
