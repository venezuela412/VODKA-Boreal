## Español

**[Descargar VODKA Boreal para Windows x64](https://github.com/venezuela412/VODKA-Boreal/releases/download/v1.0.0-pre.7/VODKA-Boreal-Win64.zip)** · [Guía para portátiles AMD](https://github.com/venezuela412/VODKA-Boreal/blob/v1.0.0-pre.7/AMD-PORTATIL.md)

**Nuevo límite de 50 FPS** para las siete resoluciones de Series X. Prueba **Recomendado → 50** con FSR Calidad. Los perfiles portátiles mantienen desactivada la generación de fotogramas.

- En equipos con poca VRAM, el núcleo reserva más margen para cargas de texturas. Con un presupuesto de Windows de 8 GiB, el objetivo pasa de 7936 a 7680 MiB. El ajuste es automático.
- Boreal libera antes los bloques vacíos y reparte la limpieza de texturas en caché mientras queda margen.
- **Grabar y jugar** permite comprobar cuántos fotogramas cumplen los tiempos de 45, 50 y 60 FPS. El TXT también indica el margen de VRAM y las esperas de paginación.

Para actualizar, pulsa la versión abajo a la izquierda y elige **Buscar actualizaciones → Actualizar y reiniciar**. Conserva tu carpeta `shader-replace`. Una instalación nueva puede fallar si falta el paquete original de shaders, que [GitHub dejó de distribuir](https://github.com/github/dmca/blob/master/2026/12/2026-12-22-take-two.md).

Compilación experimental sin firma. [Pruebas y límites](https://github.com/venezuela412/VODKA-Boreal/blob/v1.0.0-pre.7/VALIDACION.md). El rendimiento en una partida real sigue pendiente de medición.

## English

**[Download VODKA Boreal for Windows x64](https://github.com/venezuela412/VODKA-Boreal/releases/download/v1.0.0-pre.7/VODKA-Boreal-Win64.zip)** · [Quick start](https://github.com/venezuela412/VODKA-Boreal/blob/v1.0.0-pre.7/README.en.md)

**New 50 FPS cap** across all seven Series X resolutions. On an AMD handheld PC, try **Recommended → 50** with FSR Quality. Frame generation stays off.

- Boreal automatically reserves more headroom on smaller GPU budgets. With an 8 GiB Windows budget, the soft target moves from 7936 to 7680 MiB.
- Empty heaps are released sooner. Cached texture eviction is spread over several frames while headroom permits.
- **Record & play** reports the share of frames within the 45, 50 and 60 FPS budgets, minimum VRAM headroom and GPU paging stalls.

Select the version at the lower left, then **Check for updates → Update and restart**. Keep your `shader-replace` folder. A fresh install can fail if the required pack is missing because [GitHub disabled the original repositories](https://github.com/github/dmca/blob/master/2026/12/2026-12-22-take-two.md).

Unsigned preview. In-game performance still needs testing on AMD hardware.
