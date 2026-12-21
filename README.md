# VODKA Boreal

**Español** · [English](README.en.md) · [v1.0.0-pre.2 (Preview)](https://github.com/venezuela412/VODKA-Boreal/releases/tag/v1.0.0-pre.2)

Launcher portátil para consolas de mano con Windows y gráficos AMD Radeon. Elige la carpeta del juego y Boreal ajusta el perfil de Xbox Series X según la GPU y la pantalla.

**[Descargar ZIP para Windows x64](https://github.com/venezuela412/VODKA-Boreal/releases/download/v1.0.0-pre.2/VODKA-Boreal-Win64.zip)** · [SHA-256](https://github.com/venezuela412/VODKA-Boreal/releases/download/v1.0.0-pre.2/SHA256SUMS.txt) · [Versiones](https://github.com/venezuela412/VODKA-Boreal/releases)

![Inicio de Boreal con la Radeon 8060S, 1200p y límite de 45 FPS. Datos simulados.](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.2/docs/boreal-es.png)

## Primer arranque

1. Extrae el ZIP completo en una carpeta donde puedas escribir. Abre **`vodka-launcher.exe`**. Deja `vodka.exe` y la carpeta `webview2` a su lado.
2. Pulsa **Elegir carpeta** y selecciona la que contiene `MicrosoftGame.config`. Si Boreal encuentra una ruta guardada, toca **Usar esta carpeta** o **Cambiar carpeta**.
3. Deja **Recomendado** y pulsa **Jugar**. Si conservabas ajustes personalizados de otra versión, pulsa **Recomendado** una vez para aplicar el perfil nuevo.

En la pantalla principal puedes cambiar de idioma con **EN**. Con el mando, usa la cruceta o el stick izquierdo para moverte, **A** para aceptar, **B** para volver, **X** para elegir carpeta e **Y** para abrir ajustes. El selector de carpetas es el de Windows.

## Si la preparación de shaders tarda demasiado

Si sigues en la cola de la versión anterior, cancela la preparación, cierra el launcher anterior y abre el del ZIP nuevo. Conserva la caché. Con **Recomendado → Jugar**, Boreal traduce los shaders cuando faltan y aplaza parte de la compilación gráfica hasta que el juego la necesita. Al visitar una zona nueva puede haber tirones.

Si la pantalla sigue en negro, abre **Registro** y guarda las últimas líneas junto con la versión del controlador y el contador donde se detuvo. [Informar de un fallo](https://github.com/venezuela412/VODKA-Boreal/issues/new?template=bug_report.yml)

## Perfil de la ONEXFLY Apex

| Pantalla activa | Recomendado para la Radeon 8060S |
|---|---|
| 1920 × 1080 | 1080p · TAA 1:1 · 45 FPS |
| 1920 × 1200 | 1200p · TAA 1:1 · 45 FPS |

Puedes elegir **60 FPS** desde el inicio. Ambos modos nativos desactivan la generación de fotogramas. Si el juego rechaza el modo 16:10, puede volver a 1080p. En equipos como la Radeon 780M, Boreal selecciona 720p con FSR. **45 y 60 FPS son límites**. Falta medir el rendimiento sostenido en la Apex. El launcher deja el TDP en manos de la utilidad del equipo.

En zonas concurridas, Boreal reduce los peatones y el tráfico ambiental si detecta caídas sostenidas. Cuando se estabiliza el ritmo, los recupera poco a poco. Depende de la versión del juego y mantiene la resolución elegida. [Cómo funciona y cómo medirlo](AMD-PORTATIL.md#tirones-en-el-mundo-abierto)

## Actualizar desde Boreal

Si usas **pre.1**, descarga y extrae este ZIP una vez. Guarda una copia de partidas y ajustes antes de cambiar. Elige una carpeta nueva y abre el ejecutable que acabas de extraer.

Desde **pre.2**, toca la versión abajo a la izquierda y activa **Instalar al abrir** si quieres que Boreal instale la próxima versión al arrancar. Para hacerlo a mano, usa **Actualizaciones → Buscar actualizaciones → Actualizar y reiniciar**. La última opción aparece cuando hay una versión más reciente.

Boreal consulta la publicación **Latest** de este repositorio y comprueba el SHA-256 del ZIP. Los cambios en el código se distribuyen cuando se publica una versión nueva con sus archivos.

## Requisitos

Windows x64, CPU con x86-64-v3 y AVX2, Direct3D 12, Shader Model 6.6, mesh shaders y trazado de rayos por hardware. El launcher comprueba AMD Adrenalin 26.11.2 o posterior. Necesitas tu propia copia del juego de Xbox Series, [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) e Internet para los componentes que falten. Versión experimental sin firma digital.

[Guía de la Apex](AMD-PORTATIL.md) · [Pruebas y fallos conocidos](VALIDACION.md) · [Compilación](COMPILAR.md) · [Cambios](CHANGELOG.md)

Boreal deriva de [VGLALALA/vodka-rdna](https://github.com/VGLALALA/vodka-rdna/tree/d1d41b3c473be35acbacfb80e9831b65f4d375f6), basado en [VODKA de skuza](https://github.com/skuza-oss/vodka) y larp. [GNU GPL v3 o posterior](LICENSE) · [Créditos](README-RDNA.md#license-and-credits)
