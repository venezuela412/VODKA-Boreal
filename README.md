![VODKA Boreal](docs/boreal.svg)

**Español** · [English — Quick start](README.en.md) · [v1.0.0-pre.1 (Preview)](https://github.com/venezuela412/VODKA-Boreal/releases/tag/v1.0.0-pre.1)

VODKA Boreal es un launcher optimizado para consolas portátiles con Windows y gráficos AMD Radeon. Incluye perfiles de Xbox Series X para 1080p y 1200p. En la ONEXFLY Apex con Radeon 8060S, una instalación nueva empieza en **1080p a 45 FPS**.

**[Instalador para Windows x64 (.exe)](https://github.com/venezuela412/VODKA-Boreal/releases/download/v1.0.0-pre.1/VODKA-Boreal-Setup.exe)** · [ZIP portátil](https://github.com/venezuela412/VODKA-Boreal/releases/download/v1.0.0-pre.1/VODKA-Boreal-Win64.zip) · [Todas las versiones](https://github.com/venezuela412/VODKA-Boreal/releases)

## Primer arranque

Necesitas tu propia copia del juego para Xbox Series, [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) e Internet para instalar los componentes que falten.

1. Ejecuta `VODKA-Boreal-Setup.exe` y abre **VODKA Boreal** desde Inicio. Si prefieres la versión portátil, extrae el ZIP completo y abre `vodka-launcher.exe`.
2. Elige la carpeta del juego que contiene `MicrosoftGame.config`. Si te pide el núcleo, selecciona `vodka.exe` en la carpeta de Boreal.
3. En **Ajustes → Gráficos → Perfil gráfico**, elige **1080p · 45 FPS** para una pantalla 16:9 o **1200p · 45 FPS** para una 16:10.
4. Pulsa la flecha junto a **Jugar** y selecciona **Preparar y jugar**. Espera a que termine la preparación de shaders. En los siguientes arranques puedes pulsar **Jugar**.

Para cambiar la interfaz al español, abre **Settings → Launcher → Appearance → Launcher Language** y elige **Español**.

## Qué perfil elegir

| Pantalla | Para empezar | Para probar 60 FPS |
|---|---|---|
| 1920 × 1080 (16:9) | 1080p · 45 FPS | 1080p · 60 FPS |
| 1920 × 1200 (16:10) | 1200p · 45 FPS | 1200p · 60 FPS |

Los cuatro perfiles solicitan escala nativa **TAA 1:1** y desactivan la generación de fotogramas. Los de 60 FPS reducen la distancia de dibujado, el tráfico y los peatones. Si el juego no acepta el modo 16:10, puede volver a 1080p.

**45 y 60 FPS son límites.** Aún falta medir el rendimiento sostenido en la Radeon 8060S. Para comparar, recorre la misma zona con ambos perfiles y mantén la misma potencia. Boreal no modifica el TDP.

Para confirmar el perfil de consola, busca `console        Xbox Series X` en el registro del juego. La [guía de la Apex](AMD-PORTATIL.md) explica cómo medir los tiempos de fotograma y detectar si el juego cambió la resolución.

## Requisitos y actualizaciones

- Windows x64, CPU x86-64-v3 con AVX2 y GPU compatible con Direct3D 12, Shader Model 6.6, mesh shaders y trazado de rayos por hardware.
- El launcher comprueba que AMD Adrenalin sea 26.11.2 o posterior.
- Esta versión experimental no tiene firma digital. El instalador usa `%LOCALAPPDATA%\VODKA Boreal` y crea accesos en Inicio y en el escritorio.
- Las actualizaciones son manuales. Si ya usabas RDNA, guarda una copia de tus partidas y ajustes antes de instalar. Ambos launchers pueden compartir datos.

[Pruebas y fallos conocidos](VALIDACION.md) · [Uso con PowerShell](AMD-PORTATIL.md#powershell) · [Compilación](COMPILAR.md) · [Cambios](CHANGELOG.md) · [Informar de un fallo](https://github.com/venezuela412/VODKA-Boreal/issues/new?template=bug_report.yml)

## Origen y licencia

Boreal deriva de [VGLALALA/vodka-rdna](https://github.com/VGLALALA/vodka-rdna/tree/d1d41b3c473be35acbacfb80e9831b65f4d375f6), basado en [VODKA de skuza](https://github.com/skuza-oss/vodka) y larp. Se distribuye bajo la [GNU GPL v3 o posterior](LICENSE). Consulta los [créditos originales](README-RDNA.md#license-and-credits) y las licencias de los componentes de terceros.
