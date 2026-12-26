## Español

**[Descargar VODKA Boreal para Windows x64](https://github.com/venezuela412/VODKA-Boreal/releases/download/v1.0.0-pre.8/VODKA-Boreal-Win64.zip)** · [Guía para portátiles AMD](https://github.com/venezuela412/VODKA-Boreal/blob/v1.0.0-pre.8/AMD-PORTATIL.md)

Esta versión reduce el trabajo de CPU al reorganizar las texturas cuando queda poca memoria gráfica. El núcleo prepara un índice de bloques antes de bloquear la lista de texturas y agrupa liberaciones con la misma espera. Se conservan los perfiles de Series X, los límites de 45, 50 y 60 FPS y los ajustes de calidad.

**Para actualizar desde pre.7**, pulsa la versión abajo a la izquierda y elige **Buscar actualizaciones → Actualizar y reiniciar**. Conserva tu carpeta `shader-replace`. Una instalación nueva puede fallar si falta el paquete original que [GitHub dejó de distribuir](https://github.com/github/dmca/blob/master/2026/12/2026-12-22-take-two.md).

Compilación experimental sin firma. Las [pruebas de CPU](https://github.com/venezuela412/VODKA-Boreal/blob/v1.0.0-pre.8/VALIDACION.md) utilizan datos simulados. Falta medir los FPS y las pausas durante una partida.

## English

**[Download VODKA Boreal for Windows x64](https://github.com/venezuela412/VODKA-Boreal/releases/download/v1.0.0-pre.8/VODKA-Boreal-Win64.zip)** · [Quick start](https://github.com/venezuela412/VODKA-Boreal/blob/v1.0.0-pre.8/README.en.md)

This release reduces CPU work during texture compaction on AMD handheld PCs. The renderer indexes sparse heaps before locking the texture list and groups releases that share a frame and GPU submission. Series X presets, the 45, 50 and 60 FPS caps and image settings carry over.

**To update from pre.7**, select the version at the lower left, then **Check for updates → Update and restart**. Keep your `shader-replace` folder. A fresh install can fail if the required pack is missing because [GitHub disabled the original repositories](https://github.com/github/dmca/blob/master/2026/12/2026-12-22-take-two.md).

Unsigned preview. The [CPU benchmark](https://github.com/venezuela412/VODKA-Boreal/blob/v1.0.0-pre.8/scripts/bench-streaming.rs) uses synthetic data. In-game frame times still need testing on AMD hardware.
