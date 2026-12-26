# VODKA Boreal

**Español** · [English](README.en.md) · [v1.0.0-pre.10 (Preview)](https://github.com/venezuela412/VODKA-Boreal/releases/tag/v1.0.0-pre.10)

Launcher portátil para consolas de mano con Windows y gráficos AMD Radeon. Elige la carpeta del juego y Boreal ajusta el perfil de Xbox Series X según la GPU y la pantalla.

**[Descargar ZIP para Windows x64](https://github.com/venezuela412/VODKA-Boreal/releases/download/v1.0.0-pre.10/VODKA-Boreal-Win64.zip)** · [SHA-256](https://github.com/venezuela412/VODKA-Boreal/releases/download/v1.0.0-pre.10/SHA256SUMS.txt) · [Versiones](https://github.com/venezuela412/VODKA-Boreal/releases)

> **Si ya usas Boreal, actualiza desde el launcher** y conserva la carpeta `shader-replace` verificada. GitHub [bloqueó los repositorios originales](https://github.com/github/dmca/blob/master/2026/12/2026-12-22-take-two.md) el 22 de diciembre. Una instalación nueva puede quedarse sin el paquete de shaders necesario para arrancar. Ese paquete se descarga por separado.

![Inicio de Boreal con la Radeon 8060S, 1200p y límite de 45 FPS. Datos simulados.](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.10/docs/boreal-es.png)

## Empezar

1. Extrae el ZIP completo en una carpeta con permiso de escritura. Abre **`vodka-launcher.exe`**. Deja `vodka.exe` y la carpeta `webview2` a su lado.
2. Pulsa **Elegir carpeta** y selecciona la que contiene `MicrosoftGame.config`. Si ya aparece la ruta correcta, pulsa **Usar esta carpeta**.
3. Pulsa **Recomendado** y luego **Jugar**. El primer inicio puede tardar mientras descarga componentes y prepara shaders. **EN** cambia el idioma.

## Probar 50 FPS en una portátil de 8 GB de VRAM

1. Pulsa **Recomendado** y cambia el límite de **45** a **50**. Empieza en **1920 × 1080** o **1920 × 1200** según tu pantalla. Usa **FSR Calidad** y deja la distancia en **Auto**.
2. En un Z1 Extreme empieza con FSR 3.1. En una Radeon 8050S o 8060S compara FSR 3.1 y 4 en **Calidad**. Para renderizar a resolución nativa usa **TAA 1:1**. Desactiva AFMF en Adrenalin para medir los fotogramas del juego.
3. Tras preparar la caché, pulsa **Grabar y jugar** y recorre una calle con tráfico. En el TXT busca **P99**. Si queda por debajo de 22,22 ms, al menos el 99 % de los intervalos registrados en el mundo está dentro del tiempo de 45 FPS. Revisa también las pausas de más de 50 ms.

La gestión de memoria se ajusta al presupuesto que informa Windows. En una APU, la reserva de la BIOS y ese presupuesto pueden ser distintos. [Cómo interpretar la VRAM y los tirones](AMD-PORTATIL.md#memoria-gráfica-y-50-fps)

## Conservar más peatones y tráfico

En pre.10, elige **Imagen → Peatones y tráfico → 40–50 % → Aplicar**. A 50 o 60 FPS, **Auto** usa entre el 12,5 y el 25 %. La nueva opción empieza en el 50 % y mantiene ese valor si el juego se sostiene entre 45 y 60 FPS. Si sobra margen en las zonas más concurridas, prueba **60–75 %**. **Recomendado** vuelve a Auto.

Los porcentajes ajustan la aparición de peatones y vehículos ambientales donde el juego lo permite. Una calle más poblada exige más CPU. Se conservan las texturas, la escala y la distancia que elegiste. [Pruebas y límites de la versión](VALIDACION.md#qué-cambia-en-pre10)

![Selector de peatones y tráfico al 40–50 % con datos simulados](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.10/docs/boreal-poblacion.png)

## Más de 1200p

1. Abre **Resolución**. Elige **2560 × 1440** para una pantalla 16:9 o **2560 × 1600** para 16:10. Pulsa **Aplicar** y empieza a **45 FPS**.
2. En **Imagen**, prueba primero **FSR Calidad**. A 1600p, la resolución interna estimada es 1712 × 1072. Para ganar detalle, pulsa **Detalle nativo → Aplicar**. Activa FSR Native AA, texturas completas, distancia al 100 % y espera de geometría. Mantiene tu versión de FSR.
3. Usa **Grabar y jugar** en el mismo recorrido. Comprueba el último escalado observado en el TXT cuando esté disponible. Si aumentan las pausas, prueba texturas medias y distancia automática.

También puedes elegir **3840 × 2160** o **3840 × 2400**. En una pantalla más pequeña la imagen se reduce. A 2400p nativos se procesan cuatro veces los píxeles de 1200p. El límite de 60 FPS no garantiza esa tasa.

## Grabar una partida con tirones

1. Pulsa **Grabar y jugar**. Elige dónde guardar el informe. Boreal recuerda esa carpeta y puedes cambiarla en **Carpeta de informes**.
2. Juega hasta que notes el problema. Cierra el juego o pulsa **Detener**. Deja abierto el launcher hasta que termine de guardar.
3. Pulsa **Abrir carpeta** para adjuntar el ZIP o **Copiar resumen** para pegar el texto en un chat. Hay un TXT junto al ZIP.

**Jugar** abre una partida sin grabar. El informe contiene tiempos por fotograma, uso de CPU, GPU y memoria, ajustes gráficos y eventos del juego. Todo queda en tu equipo hasta que decidas compartirlo. [Qué incluye el informe y cómo leerlo](AMD-PORTATIL.md#grabar-un-informe)

## Controles

| Dónde | Acción | Teclado | Mando |
|---|---|---|---|
| Juego | Mostrar u ocultar FPS | F9 | View + R3 |
| Juego | Abrir o cerrar ajustes | F10 | View + Menu |
| Juego | Cambiar pestaña de ajustes | Re Pág / Av Pág | LB / RB |
| Inicio | Mostrar FPS al arrancar | F9 | Botón **FPS al iniciar** |
| Inicio | Ajustes y partidas | F10 | Y |
| Inicio | Gestionar mods | Ctrl + M | Botón **Mods** |

**View** tiene dos rectángulos y **Menu** tiene tres líneas. R3 es el clic del stick derecho. Pulsa las dos teclas del mando a la vez. Usa la cruceta para moverte, A para aceptar y B para volver. Cambia los mods con el juego cerrado.

## Imagen y rendimiento

Los perfiles portátiles usan **Xbox Series X sin generación de fotogramas**. El límite inicial es 45 FPS. Prueba 50 y 60 en la misma zona después de preparar la caché. Los FPS sostenidos dependen de la escena, la potencia y la temperatura.

| Equipo y pantalla | Punto de partida con Recomendado |
|---|---|
| Z1 Extreme, 780M, 880M o 890M con pantalla de 1080p o más | 1080p · FSR Calidad |
| 8050S o 8060S con pantalla de 1080p o 1200p | 1080p en 16:9 o 1200p en 16:10 · FSR Ultra calidad |
| Pantalla por debajo de 1920 × 1080 | 720p · FSR Ultra calidad |

Abre **Imagen** para cambiar la escala, la versión de FSR, las texturas y la distancia de dibujado. **TAA 1:1** pide resolución interna nativa. **FSR Native AA** aplica antialiasing a escala nominal 1,0 con redondeo de dimensiones. **FSR Ultra calidad** y **Calidad** reconstruyen la salida desde una resolución menor.

**Recomendado** pide FSR 4 en las APU que Boreal reconoce como compatibles, incluidas las Radeon 8050S y 8060S. El [SDK 2.4 de AMD](https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/releases/tag/v2.4.0) incluye FSR 4.1.2. En un Z1 Extreme se mantiene FSR 3.1. Puedes probar **Imagen → FSR 4 · Experimental** en equipos sin soporte confirmado.

**Auto** deja elegir al núcleo. Su valor predeterminado es FSR 3.1 en Radeon anteriores a RDNA 4 y FSR 4 en las RX 9000. Mira **F10 → Graphics → FSR version → running** para ver el proveedor que declara el SDK. [Ejemplo del panel con datos simulados](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.4/docs/boreal-f10.png). Si FSR 4 va más lento, cambia a 3.1 y compara el mismo recorrido.

Si aparecen objetos tarde, prueba **Imagen → Esperar a la geometría**. Puede introducir pausas al compilar algo nuevo. Si ves destellos blancos, compara con **TAA 1:1** en la misma escena y guarda el **Registro**. [Guía de diagnóstico](AMD-PORTATIL.md#tirones-en-el-mundo-abierto) · [Informar de un fallo](https://github.com/venezuela412/VODKA-Boreal/issues/new?template=bug_report.yml)

Para medir el coste de cada versión, [compara el mismo recorrido con FSR 3.1 y 4](AMD-PORTATIL.md#comparar-fsr-31-y-4-sin-generar-fotogramas). El informe muestra el proveedor activo y descarta las pasadas que no puede confirmar.

### Tráfico y caídas de FPS

Para probar **60 FPS sin Frame Gen**, pulsa **Recomendado** y después elige **Resolución → 1920 × 1080 → Aplicar** y **60 FPS**. Desactiva AFMF en Adrenalin. Compara el mismo cruce con la caché preparada. A 60 FPS cada fotograma tiene 16,67 ms. Usa **F9** para ver el rendimiento y **F10** para confirmar el escalador. Prueba **TAA 1:1** si quieres renderizado nativo.

Si los fotogramas se retrasan de forma sostenida, Boreal reduce gradualmente los peatones y vehículos ambientales donde el juego lo permite. Si detecta saturación sostenida de la GPU, suspende los recortes de población. Con el ritmo recuperado vuelve a subir la densidad. [Medir el efecto de los NPC](AMD-PORTATIL.md#comparar-la-densidad-de-población) · [Grabar un informe](AMD-PORTATIL.md#grabar-un-informe)

## Actualizar sin perder partidas

Desde pre.2, pulsa la versión abajo a la izquierda y elige **Buscar actualizaciones → Actualizar y reiniciar**. Si instalas el ZIP en otra carpeta, conserva la anterior, haz una copia de las partidas y copia tu carpeta `shader-replace` verificada junto al nuevo ejecutable. Comprueba en **Ajustes → Lanzador → Carpetas** que las rutas de datos y caché sean las mismas. Si ya coinciden, no muevas nada. Verifica tu partida antes de borrar la carpeta anterior. Algunos shaders pueden recompilarse.

## Requisitos

Windows x64, CPU con x86-64-v3 y AVX2, Direct3D 12, Shader Model 6.6, mesh shaders y trazado de rayos por hardware. El launcher comprueba AMD Adrenalin 26.11.2 o posterior. Necesitas tu propia copia del juego de Xbox Series, [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) e Internet para los componentes que falten. Versión experimental sin firma digital.

[Guía para portátiles AMD](AMD-PORTATIL.md) · [Pruebas y fallos conocidos](VALIDACION.md) · [Compilación](COMPILAR.md) · [Cambios](CHANGELOG.md)

Boreal deriva de [VGLALALA/vodka-rdna](https://github.com/VGLALALA/vodka-rdna/tree/d1d41b3c473be35acbacfb80e9831b65f4d375f6), basado en [VODKA de skuza](https://github.com/skuza-oss/vodka) y larp. [GNU GPL v3 o posterior](LICENSE) · [Créditos](README-RDNA.md#license-and-credits)
