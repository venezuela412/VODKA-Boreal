# VODKA Boreal

[Español](README.md) · **English** · [v1.0.0-pre.2 (Preview)](https://github.com/venezuela412/VODKA-Boreal/releases/tag/v1.0.0-pre.2)

Portable launcher for AMD handheld PCs running Windows. Choose your game folder and Boreal selects an Xbox Series X preset based on your GPU and display.

**[Download the Windows x64 ZIP](https://github.com/venezuela412/VODKA-Boreal/releases/download/v1.0.0-pre.2/VODKA-Boreal-Win64.zip)** · [SHA-256](https://github.com/venezuela412/VODKA-Boreal/releases/download/v1.0.0-pre.2/SHA256SUMS.txt) · [Releases](https://github.com/venezuela412/VODKA-Boreal/releases)

![Boreal home screen with a simulated Radeon 8060S, 1200p and a 45 FPS cap.](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.2/docs/boreal-en.png)

## Quick start

1. Extract the entire ZIP into a folder you can write to. Run **`vodka-launcher.exe`**. Keep `vodka.exe` and the `webview2` folder next to it.
2. Tap **Choose folder** and select the folder containing `MicrosoftGame.config`. If Boreal finds a saved path, tap **Use this folder** or **Change folder**.
3. Leave **Recommended** selected and tap **Play**. If you kept custom settings from an earlier version, tap **Recommended** once to apply the new preset.

Tap **EN** to switch from Spanish to English. On the home screen use the D-pad or left stick to move, **A** to select, **B** to go back, **X** to choose a folder and **Y** for settings. Windows handles the folder picker.

## If shader preparation stalls

If the previous release is still compiling, cancel preparation, close the old launcher and run the new one. Keep your cache. **Recommended → Play** translates shaders on a cold start and defers some graphics pipeline compilation until the game needs it. You may see stutter when entering a new area.

If the screen stays black, open **Logs** and save the last few lines, the driver version and the last visible counter. [Report an issue](https://github.com/venezuela412/VODKA-Boreal/issues/new?template=bug_report.yml)

## ONEXFLY Apex

| Active display | Recommended for the Radeon 8060S |
|---|---|
| 1920 × 1080 | 1080p · TAA 1:1 · 45 FPS |
| 1920 × 1200 | 1200p · TAA 1:1 · 45 FPS |

Select **60 FPS** on the home screen to try the higher cap. Both native modes disable frame generation. If the game rejects 16:10, it may fall back to 1080p. GPUs such as the Radeon 780M default to 720p with FSR. **45 and 60 FPS are caps**. Sustained performance on the Apex remains unmeasured. Use the handheld's own utility to control power.

In busy areas, Boreal reduces ambient pedestrian and traffic density after sustained frame delays, then gradually restores it as frame times settle. This requires a compatible game build and leaves your chosen resolution in place.

## In-app updates

Coming from **pre.1**? Back up your saves and settings, download this ZIP once, extract it into a new folder and run the new launcher.

From **pre.2** onward, tap the version in the lower left and turn on **Install on startup** to install future updates automatically. For manual updates, use **Updates → Check for updates → Update and restart**. The last button appears when an update is available.

Boreal checks this repository's **Latest** release and verifies the ZIP's SHA-256 checksum. Code changes reach users when a new release is published with its files.

## Requirements

Windows x64, an x86-64-v3 CPU with AVX2, Direct3D 12, Shader Model 6.6, mesh shaders and hardware ray tracing. The launcher checks for AMD Adrenalin 26.11.2 or newer. Bring your own Xbox Series game files, [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) and an internet connection to fetch missing components. This preview is unsigned.

[Apex guide](AMD-PORTATIL.md) · [Tests and known issues](VALIDACION.md) · [Build guide](COMPILAR.md) · [Changelog](CHANGELOG.md)

Based on [VGLALALA/vodka-rdna](https://github.com/VGLALALA/vodka-rdna/tree/d1d41b3c473be35acbacfb80e9831b65f4d375f6), [skuza's VODKA](https://github.com/skuza-oss/vodka) and larp. [GNU GPL v3 or later](LICENSE) · [Credits](README-RDNA.md#license-and-credits)
