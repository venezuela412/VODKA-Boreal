# VODKA Boreal

[Español](README.md) · **English** · [v1.0.0-pre.13 (Preview)](https://github.com/venezuela412/VODKA-Boreal/releases/tag/v1.0.0-pre.13)

Portable launcher for AMD handheld PCs running Windows. Choose your game folder and Boreal selects an Xbox Series X preset based on your GPU and display.

**[Download the Windows x64 ZIP](https://github.com/venezuela412/VODKA-Boreal/releases/download/v1.0.0-pre.13/VODKA-Boreal-Win64.zip)** · [SHA-256](https://github.com/venezuela412/VODKA-Boreal/releases/download/v1.0.0-pre.13/SHA256SUMS.txt) · [Releases](https://github.com/venezuela412/VODKA-Boreal/releases)

> **Already using Boreal?** Update from the lower left of the launcher. Keep your verified `shader-replace` folder. GitHub [disabled the upstream repositories](https://github.com/github/dmca/blob/master/2026/12/2026-12-22-take-two.md) on December 22. A fresh install can stall if the required shader pack is unavailable. The ZIP does not include that pack.

![Boreal home screen with a simulated Radeon 8060S, 1200p and a 50 FPS cap.](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.13/docs/boreal-en.png)

## Quick start

1. Extract the entire ZIP into a writable folder. Open **`vodka-launcher.exe`**. Keep `vodka.exe` and the `webview2` folder next to it. Tap **EN** to switch from Spanish.
2. Tap **Choose folder** and select the folder containing `MicrosoftGame.config`. If the saved path is correct, tap **Use this folder**.
3. Tap **Play**. The first launch can take a while as components download and shaders compile.

## Automatic setup

Boreal checks your active GPU, CPU threads, memory and primary display on startup and before playing. It chooses the output size, FPS cap, FSR version and mode, textures, draw distance and traffic density. Open **Settings → Graphics** to see the profile.

Boreal preserves existing manual settings. To switch back, tap **Use automatic** once on the home screen. Changing image settings, resolution or the FPS cap by hand returns to manual mode. Each launcher profile remembers its own choice.

![Automatic settings on a simulated Radeon 8060S](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.13/docs/boreal-settings.png)

**F10** opens settings. In the launcher, **Mods**, **Saves**, **System** and **Logs** each have their own page. In the game, use the new sidebar to switch F10 categories. The compact **F9** panel shows FPS, 1% lows and 0.1% lows when samples are available with frame generation off.

## Above 1200p

1. Open **Resolution**. Pick **2560 × 1440** for a 16:9 screen or **2560 × 1600** for 16:10. Tap **Apply** and start at **45 FPS**.
2. In **Image**, try **FSR Quality** first. At 1600p, the estimated render size is 1712 × 1072. For more detail, choose **Native detail → Apply**. This sets FSR Native AA, full textures, 100% draw distance and geometry waits. It keeps your FSR version.
3. Use **Record & play** on the same route. Check the last observed scaling in the TXT when available. If stutters increase, try medium textures and automatic draw distance.

**3840 × 2160** and **3840 × 2400** are also available. A smaller display downsamples the image. Native 2400p processes four times as many pixels as 1200p. A 60 FPS cap cannot guarantee that frame rate.

## Record a stutter or crash

1. Select **Record & play** and choose where to save reports. Boreal remembers the folder. Use **Report folder** to change it.
2. Play until the issue occurs. Exit the game or press **Stop**. Keep the launcher open until it finishes saving.
3. Select **Open folder** to attach the ZIP or **Copy summary** to paste the text into a chat. A matching TXT sits next to the ZIP.

**Play** starts a session without recording. Reports include frame times, CPU, GPU and memory usage, graphics settings and selected events. They stay on your device until you share them. If the game crashes, Boreal saves the data it received. If the launcher also stops, look for a partial `Boreal-…` folder.

## Controls

| Where | Action | Keyboard | Gamepad |
|---|---|---|---|
| Game | Toggle FPS | F9 | View + R3 |
| Game | Toggle settings | F10 | View + Menu |
| Game | Change settings tab | Page Up / Page Down | LB / RB |
| Game | Next settings group | — | Y |
| Game | Reset selected setting | — | X |
| Launcher | Switch sections | — | LB / RB |
| Settings | Switch categories | — | LT / RT |
| Settings | Open Groups or Details | — | Y / X |
| Text or number editor | Erase, apply or cancel | Backspace / Enter / Esc | X / Y / B |
| Home | Show FPS on launch | F9 | **FPS at launch** button |
| Home | Open settings | F10 | Y |
| Home | Manage mods | Ctrl + M | **Mods** button |

View has two overlapping squares. Menu has three lines. R3 means pressing the right stick. Press both buttons together. Use the D-pad to move, A to select and B to go back. Close the game before changing mods.

In **Settings → Advanced**, press **Y** to jump to a group or **X** for details on the selected setting. Tap a value to open the list or keyboard. Press **B** in the editor to discard changes. File and folder selection opens the Windows picker.

**In game**, swipe right from the top left corner across at least one eighth of the window in under a second. Drag the labels to scroll or tap the arrows in the sidebar. If Windows intercepts the gesture, press **View + Menu** or **F10**.

### F10 language and help

Go to **Settings → Launcher → Launcher Language** and choose a language or follow Windows. F9 and F10 follow this selection the next time you start the game, even if a previous profile specified a different overlay language. The game language and subtitles stay separate. The panels support Spanish, Simplified Chinese and English. Other languages fall back to English.

Open **F10 → Advanced** and highlight a setting to read its description on the right. **X** resets the value in the game and opens **Details** in the launcher. [Spanish panel example](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.13/docs/boreal-f10-advanced-es.png)

[Advanced settings](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.13/docs/boreal-avanzado.png) · [Groups](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.13/docs/boreal-grupos.png) · [Keyboard](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.13/docs/boreal-teclado.png) · [F10 panel with simulated data](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.13/docs/boreal-f10-advanced.png)

## Image quality and performance

Handheld presets use **Xbox Series X with frame generation off**. Automatic mode selects a 45 or 50 FPS cap. You can manually select 60. Sustained performance depends on the scene, power and cooling.

| Hardware and display | Typical automatic settings |
|---|---|
| Z1 Extreme, 780M, 880M or 890M at 1080p or above | 1080p · 45 FPS · FSR Quality |
| 8050S or 8060S at 1080p or 1200p | 1080p at 16:9 or 1200p at 16:10 · 50 FPS with FSR Quality when resources allow, otherwise 45 |
| Display below 1920 × 1080 | 720p · FSR Ultra Quality |

Open **Image** to change render scale, FSR version, textures and draw distance. **TAA 1:1** requests native rendering. **FSR Native AA** requests a nominal 1.0 scale and rounds dimensions to multiples of 16. **FSR Ultra Quality** and **Quality** reconstruct the output from a smaller picture.

**Automatic** requests FSR 4 when memory allows on supported APUs that Boreal recognizes, including Radeon 8050S and 8060S. [AMD SDK 2.4](https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/releases/tag/v2.4.0) includes FSR 4.1.2. The Z1 Extreme starts on FSR 3.1. You can try **Image → FSR 4 · Experimental** on hardware without confirmed support.

**Auto** uses the core default of FSR 3.1 on pre-RDNA 4 Radeon GPUs and FSR 4 on RX 9000 cards. Check **F10 → Graphics → FSR version → running** for the provider reported by the SDK. [Sample panel with simulated data](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.13/docs/boreal-f10.png). If FSR 4 runs slower, switch to 3.1 and compare the same route. Boreal retries 3.1 when available if 4 refuses to initialize without returning a handle. No FSR mods are bundled.

For late objects, try **Image → Wait for geometry**. New shaders may cause longer pauses. For white flashes, compare with **TAA 1:1** at the same spot and save the **Logs**. The Windows commit warning refers to remaining allocation capacity. Check **Task Manager → Performance → Memory → Committed** and the system page file. [Report an issue](https://github.com/venezuela412/VODKA-Boreal/issues/new?template=bug_report.yml)

For a repeatable comparison, record a route with `test-route.ps1`. Run it once per provider with `-Fsr 3.1` and `-Fsr 4`, keeping `-FsrMode UltraQuality -StaticProfile` and the same cap. The CSV records the requested and running versions. Only confirmed runs enter the averages. See [the route commands](AMD-PORTATIL.md#comparar-fsr-31-y-4-sin-generar-fotogramas).

### Frame drops in traffic

For **60 FPS without frame generation**, select **Resolution → 1920 × 1080 → Apply** and **60 FPS**. Turn off AFMF in Adrenalin. Drive through the same busy junction with a warm cache. At 60 FPS each frame has 16.67 ms. Use **F9** for performance and **F10** to check the active upscaler. For native rendering, choose **TAA 1:1**.

If frames keep running late, Boreal gradually reduces ambient pedestrians and traffic where supported. It pauses cuts under sustained GPU saturation and restores density as frame times settle. Use **Record & play** and include the approximate time of the slowdown, what happened on screen and the power limit in watts. Pipeline, texture and GPU waits can overlap.

For repeatable tests with `test-route.ps1`, compare `-Population Fixed` with `-Population Adaptive` using the same `-Native 1080p -FrameRate 60` options. Use `-Population Keep50` or `-Population Keep75` to test the new options. All four settings limit background pipeline compilation to two workers.

## Update and keep your saves

From pre.2 onward, select the version at the lower left, then **Check for updates → Update and restart**. For a separate install, keep the old folder, back up your saves and copy your verified `shader-replace` folder next to the new executable. Compare the data and cache paths in **Settings → Launcher → Folders**. If they match, there is nothing to move. Load your save before removing the old folder. Some shaders may rebuild.

## Requirements

Windows x64, an x86-64-v3 CPU with AVX2, Direct3D 12, Shader Model 6.6, mesh shaders and hardware ray tracing. The launcher checks for AMD Adrenalin 26.11.2 or newer. Bring your own Xbox Series game files, [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) and an internet connection to fetch missing components. This preview is unsigned.

[AMD handheld guide (Spanish)](AMD-PORTATIL.md) · [Tests and known issues](VALIDACION.md) · [Build guide](COMPILAR.md) · [Changelog](CHANGELOG.md)

Based on [VGLALALA/vodka-rdna](https://github.com/VGLALALA/vodka-rdna/tree/d1d41b3c473be35acbacfb80e9831b65f4d375f6), [skuza's VODKA](https://github.com/skuza-oss/vodka) and larp. [GNU GPL v3 or later](LICENSE) · [Credits](README-RDNA.md#license-and-credits)
