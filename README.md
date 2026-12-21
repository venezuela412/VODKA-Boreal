![VODKA Boreal para AMD Radeon](docs/boreal.svg)

# VODKA Boreal

**Launcher experimental para Windows x64 y AMD Radeon.** Boreal incluye cuatro perfiles de imagen nativa para la ONEXFLY Apex con Ryzen AI Max+ 395 y Radeon 8060S. Los cuatro seleccionan Xbox Series X, usan la escala 1/1 del juego con TAA y desactivan la generación de fotogramas.

[Descargar para Windows](https://github.com/venezuela412/VODKA-Boreal/releases/download/v1.0.0-pre.1/VODKA-Boreal-Win64.zip) · [Guía de la Apex](AMD-PORTATIL.md) · [Pruebas y limitaciones](VALIDACION.md) · [Versiones](https://github.com/venezuela412/VODKA-Boreal/releases)

## Empezar en la Apex

1. Descomprime **VODKA-Boreal-Win64.zip** en una carpeta nueva. Si ya usabas RDNA, conserva tu copia anterior y respalda los datos. Boreal reutiliza las rutas de configuración para mantener las partidas y los controles.
2. Abre `vodka-launcher.exe` y selecciona la carpeta de tu copia del juego para Xbox Series, con `MicrosoftGame.config`. Si te pide el núcleo, usa el `vodka.exe` de la misma descarga.
3. En **Ajustes → Gráficos → Perfil gráfico** selecciona **1080p · 45 FPS** para una pantalla 16:9 o **1200p · 45 FPS** para una pantalla 16:10. Comprueba que la tarjeta muestre **Series X** y **TAA 1:1**. Desactiva los ajustes manuales si quieres conservar el perfil bloqueado.
4. Deja terminar la preparación de shaders. Prueba la misma escena con la caché caliente antes de pasar a 60 FPS. Entre 40 y 65 W, ajusta la potencia en la utilidad de la consola y registra la temperatura y el consumo sostenidos.

> **45 y 60 FPS son límites configurados.** Falta medir el rendimiento y la estabilidad sobre una 8060S real. La compilación no tiene firma digital.

## Perfiles de imagen nativa

| Perfil | Salida solicitada | Presupuesto por fotograma | Distancia de dibujado | Peatones y tráfico |
|---|---|---|---|---|
| 1080p · 45 FPS | 1920 × 1080 | 22,22 ms | 60 % | 50 % |
| 1080p · 60 FPS | 1920 × 1080 | 16,67 ms | 50 % | 40 % |
| 1200p · 45 FPS | 1920 × 1200 | 22,22 ms | 60 % | 50 % |
| 1200p · 60 FPS | 1920 × 1200 | 16,67 ms | 50 % | 40 % |

El perfil inicial de una Radeon 8060S sin ajustes guardados es 1080p a 45 FPS. Los perfiles alternativos **Portátil 45** y **Portátil 60** también seleccionan Series X por defecto y utilizan FSR 3.1 a 720p. Los perfiles de escritorio Bajo y Medio siguen disponibles con Series S.

### Cómo comprobar que está activo Series X

El launcher pasa `--console series-x` al [núcleo de ejecución](apps/larp/src/run.rs). Esto selecciona el perfil de consola que el juego detecta y la distribución de memoria de Series X. Necesitas tus propios archivos compatibles de Xbox Series. El launcher no incluye ni convierte una copia del juego.

Busca esta línea en el registro del juego.

```text
console        Xbox Series X
```

En una [prueba de recorrido](AMD-PORTATIL.md#cómo-saber-si-mantiene-el-ritmo) revisa `ReportedConsole=series-x`, `NativeSettingsRead=True`, `Fallback=False` y `Result=done`. Si falta la confirmación de Series X, la prueba se guarda en el CSV y queda fuera del promedio.

**1200p** necesita el soporte 16:10 integrado. Si no se aplica, el juego puede volver a 1080p. El registro confirma los ajustes leídos. Medir el tamaño efectivo de los búferes y la cadencia requiere una captura en el dispositivo.

## Requisitos

- Windows x64, procesador x86-64-v3 con AVX2 y GPU con Direct3D 12, Shader Model 6.6, mesh shaders y trazado de rayos por hardware.
- AMD Adrenalin 26.11.2 o posterior según la comprobación heredada de RDNA. Usa un controlador compatible con tu equipo.
- [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) y acceso a Internet para los componentes que falten en la primera instalación.
- Tu copia del juego. El paquete no contiene el juego, claves ni partidas.

## Inicio por PowerShell

Desde la carpeta del ZIP extraído, sustituye la ruta de ejemplo por la del juego.

```powershell
.\play.ps1 -Game 'D:\Juegos\MiCopia' -Native 1080p -FrameRate 45
.\play.ps1 -Native 1200p -FrameRate 60
```

Para comprobar perfiles y análisis de tiempos sin abrir el juego, ejecuta `.\scripts\test-handheld.ps1`. Consulta la [guía de configuración y copias de seguridad](AMD-PORTATIL.md#powershell) antes de usar los scripts.

## Actualizaciones y código

Las actualizaciones de Boreal son manuales. Usa [Releases](https://github.com/venezuela412/VODKA-Boreal/releases) y extrae cada versión en una carpeta nueva. Comprueba la descarga con `Get-FileHash .\VODKA-Boreal-Win64.zip -Algorithm SHA256` y compara el resultado con `SHA256SUMS.txt`.

- [Diagnóstico de problemas en AMD y comparación con otras versiones](AMD-PORTATIL.md#diagnóstico-y-fuentes)
- [Compilación desde el código fuente](COMPILAR.md)
- [Cambios de Boreal](CHANGELOG.md)
- [Informe de validación](VALIDACION.md)
- [Documentación de la base RDNA en inglés](README-RDNA.md)
- [Informar de un fallo](https://github.com/venezuela412/VODKA-Boreal/issues/new?template=bug_report.yml)

Al informar de un cierre incluye perfil, controlador, TDP sostenido y pasos para reproducirlo. Revisa los registros y elimina datos personales antes de adjuntarlos.

## Origen y licencia

Boreal deriva de [VGLALALA/vodka-rdna](https://github.com/VGLALALA/vodka-rdna/tree/d1d41b3c473be35acbacfb80e9831b65f4d375f6), basado en [VODKA de skuza](https://github.com/skuza-oss/vodka) y larp. Conserva los [créditos del proyecto original](README-RDNA.md#license-and-credits) y el historial de contribuciones. Se distribuye bajo la [GNU GPL v3 o posterior](LICENSE). Los componentes de terceros conservan sus propios avisos y licencias.
