# VODKA Boreal

**Español** · [English](README.en.md) · [v1.0.0-pre.13 (Preview)](https://github.com/venezuela412/VODKA-Boreal/releases/tag/v1.0.0-pre.13)

Launcher portátil para consolas de mano con Windows y gráficos AMD Radeon. Elige la carpeta del juego y Boreal ajusta el perfil de Xbox Series X según la GPU y la pantalla.

**[Descargar ZIP para Windows x64](https://github.com/venezuela412/VODKA-Boreal/releases/download/v1.0.0-pre.13/VODKA-Boreal-Win64.zip)** · [SHA-256](https://github.com/venezuela412/VODKA-Boreal/releases/download/v1.0.0-pre.13/SHA256SUMS.txt) · [Versiones](https://github.com/venezuela412/VODKA-Boreal/releases)

> **Si ya usas Boreal, actualiza desde el launcher** y conserva la carpeta `shader-replace` verificada. GitHub [bloqueó los repositorios originales](https://github.com/github/dmca/blob/master/2026/12/2026-12-22-take-two.md) el 22 de diciembre. Una instalación nueva puede quedarse sin el paquete de shaders necesario para arrancar. Ese paquete se descarga por separado.

![Inicio de Boreal con la Radeon 8060S, 1200p y límite de 50 FPS. Datos simulados.](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.13/docs/boreal-es.png)

## Empezar

1. Extrae el ZIP completo en una carpeta con permiso de escritura. Abre **`vodka-launcher.exe`**. Deja `vodka.exe` y la carpeta `webview2` a su lado.
2. Pulsa **Elegir carpeta** y selecciona la que contiene `MicrosoftGame.config`. Si ya aparece la ruta correcta, pulsa **Usar esta carpeta**.
3. Pulsa **Jugar**. El primer inicio puede tardar mientras se preparan los componentes y los shaders. **EN** cambia el idioma.

## El perfil automático

Al abrir el launcher y antes de jugar, Boreal comprueba la GPU, los hilos disponibles, la memoria y la pantalla principal. Elige la resolución, el límite de FPS, la versión y calidad de FSR, las texturas, la distancia y la densidad de tráfico. Puedes ver el resultado en **Ajustes → Gráficos**.

Si ya habías elegido un perfil manual, Boreal lo conserva. Para volver al modo automático, pulsa **Usar automático** una vez en Inicio. Cambiar la imagen, la resolución o el límite a mano vuelve a activar el modo manual. Cada perfil del launcher recuerda esa elección.

![Ajustes automáticos con una Radeon 8060S simulada](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.13/docs/boreal-ajustes.png)

**F10** abre Ajustes. En el launcher tienes acceso directo a **Mods**, **Partidas**, **Sistema** y **Registro**. Dentro del juego, el menú lateral de F10 permite cambiar de categoría. El panel compacto de **F9** muestra los FPS y los mínimos del 1 % y del 0,1 % cuando hay muestras disponibles sin generación de fotogramas.

[Cómo se elige el perfil](AMD-PORTATIL.md#perfil-automático) · [Pruebas y limitaciones](VALIDACION.md#español-en-f9-y-f10)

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
| Juego | Siguiente grupo de ajustes | — | Y |
| Juego | Restablecer el ajuste seleccionado | — | X |
| Launcher | Cambiar de sección | — | LB / RB |
| Ajustes | Cambiar de categoría | — | LT / RT |
| Ajustes | Abrir Grupos o Detalles | — | Y / X |
| Editor de texto o números | Borrar, aplicar o cancelar | Retroceso / Intro / Esc | X / Y / B |
| Inicio | Mostrar FPS al arrancar | F9 | Botón **FPS al iniciar** |
| Inicio | Abrir ajustes | F10 | Y |
| Inicio | Gestionar mods | Ctrl + M | Botón **Mods** |

**View** tiene dos rectángulos y **Menu** tiene tres líneas. R3 es el clic del stick derecho. Pulsa las dos teclas del mando a la vez. Usa la cruceta para moverte, A para aceptar y B para volver. Cambia los mods con el juego cerrado.

En **Ajustes → Avanzado**, pulsa **Y** para saltar a un grupo y **X** para ver qué hace una opción. Toca un valor para abrir la lista o el teclado. En el editor puedes cancelar con **B** sin cambiar el valor anterior. Para elegir archivos y carpetas se abre el selector de Windows.

**En el juego**, desliza un dedo desde la esquina superior izquierda hacia la derecha al menos un octavo del ancho de la ventana, en menos de un segundo. Arrastra la lista por las etiquetas o pulsa las flechas de la barra lateral. Si Windows no envía el gesto a la ventana, usa **View + Menu** o **F10**.

### Idioma y ayuda de F10

Si el launcher ya está en español, inicia el juego y abre **F10 → Avanzado**. Selecciona una opción con la cruceta para leer la explicación a la derecha. En el juego, **X** restablece el valor. En el launcher, **X** abre [Detalles](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.13/docs/boreal-ayuda.png).

Para cambiar el idioma, abre [Ajustes → Lanzador → Idioma del lanzador](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.13/docs/boreal-idioma.png) y elige **Español** o **Usar el idioma del sistema**. F9 y F10 siguen esa selección la próxima vez que inicies el juego, aunque antes hubieras elegido otro idioma para el panel. El idioma del juego y los subtítulos se configuran por separado. Los paneles admiten español, chino simplificado e inglés. Para otros idiomas se usa inglés.

[Ajustes avanzados](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.13/docs/boreal-avanzado.png) · [Grupos](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.13/docs/boreal-grupos.png) · [Teclado](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.13/docs/boreal-teclado.png) · [Panel F10 con datos simulados](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.13/docs/boreal-f10-advanced-es.png)

## Imagen y rendimiento

Los perfiles portátiles usan **Xbox Series X sin generación de fotogramas**. El límite automático es de 45 o 50 FPS. Puedes elegir 60 manualmente. Los FPS sostenidos dependen de la escena, la potencia y la temperatura.

| Equipo y pantalla | Perfil automático habitual |
|---|---|
| Z1 Extreme, 780M, 880M o 890M con pantalla de 1080p o más | 1080p · 45 FPS · FSR Calidad |
| 8050S o 8060S con pantalla de 1080p o 1200p | 1080p en 16:9 o 1200p en 16:10 · 50 FPS con FSR Calidad si hay margen, 45 en el resto |
| Pantalla por debajo de 1920 × 1080 | 720p · FSR Ultra calidad |

Abre **Imagen** para cambiar la escala, la versión de FSR, las texturas y la distancia de dibujado. **TAA 1:1** pide resolución interna nativa. **FSR Native AA** aplica antialiasing a escala nominal 1,0 con redondeo de dimensiones. **FSR Ultra calidad** y **Calidad** reconstruyen la salida desde una resolución menor.

**Automático** pide FSR 4 cuando hay margen de memoria en las APU que Boreal reconoce como compatibles, incluidas las Radeon 8050S y 8060S. El [SDK 2.4 de AMD](https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/releases/tag/v2.4.0) incluye FSR 4.1.2. En un Z1 Extreme se mantiene FSR 3.1. Puedes probar **Imagen → FSR 4 · Experimental** en equipos sin soporte confirmado.

**Auto** deja elegir al núcleo. Su valor predeterminado es FSR 3.1 en Radeon anteriores a RDNA 4 y FSR 4 en las RX 9000. Mira **F10 → Gráficos → Versión de FSR → En uso** para ver el proveedor que declara el SDK. [Ejemplo del panel con datos simulados](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.13/docs/boreal-f10-es.png). Si FSR 4 va más lento, cambia a 3.1 y compara el mismo recorrido.

Si aparecen objetos tarde, prueba **Imagen → Esperar a la geometría**. Puede introducir pausas al compilar algo nuevo. Si ves destellos blancos, compara con **TAA 1:1** en la misma escena y guarda el **Registro**. [Guía de diagnóstico](AMD-PORTATIL.md#tirones-en-el-mundo-abierto) · [Informar de un fallo](https://github.com/venezuela412/VODKA-Boreal/issues/new?template=bug_report.yml)

Para medir el coste de cada versión, [compara el mismo recorrido con FSR 3.1 y 4](AMD-PORTATIL.md#comparar-fsr-31-y-4-sin-generar-fotogramas). El informe muestra el proveedor activo y descarta las pasadas que no puede confirmar.

### Tráfico y caídas de FPS

Para probar **60 FPS sin Frame Gen**, elige **Resolución → 1920 × 1080 → Aplicar** y **60 FPS**. Desactiva AFMF en Adrenalin. Compara el mismo cruce con la caché preparada. A 60 FPS cada fotograma tiene 16,67 ms. Usa **F9** para ver el rendimiento y **F10** para confirmar el escalador. Prueba **TAA 1:1** si quieres renderizado nativo.

Si los fotogramas se retrasan de forma sostenida, Boreal reduce gradualmente los peatones y vehículos ambientales donde el juego lo permite. Si detecta saturación sostenida de la GPU, suspende los recortes de población. Con el ritmo recuperado vuelve a subir la densidad. [Medir el efecto de los NPC](AMD-PORTATIL.md#comparar-la-densidad-de-población) · [Grabar un informe](AMD-PORTATIL.md#grabar-un-informe)

## Actualizar sin perder partidas

Desde pre.2, pulsa la versión abajo a la izquierda y elige **Buscar actualizaciones → Actualizar y reiniciar**. Si instalas el ZIP en otra carpeta, conserva la anterior, haz una copia de las partidas y copia tu carpeta `shader-replace` verificada junto al nuevo ejecutable. Comprueba en **Ajustes → Lanzador → Carpetas** que las rutas de datos y caché sean las mismas. Si ya coinciden, no muevas nada. Verifica tu partida antes de borrar la carpeta anterior. Algunos shaders pueden recompilarse.

## Requisitos

Windows x64, CPU con x86-64-v3 y AVX2, Direct3D 12, Shader Model 6.6, mesh shaders y trazado de rayos por hardware. El launcher comprueba AMD Adrenalin 26.11.2 o posterior. Necesitas tu propia copia del juego de Xbox Series, [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) e Internet para los componentes que falten. Versión experimental sin firma digital.

[Guía para portátiles AMD](AMD-PORTATIL.md) · [Pruebas y fallos conocidos](VALIDACION.md) · [Compilación](COMPILAR.md) · [Cambios](CHANGELOG.md)

Boreal deriva de [VGLALALA/vodka-rdna](https://github.com/VGLALALA/vodka-rdna/tree/d1d41b3c473be35acbacfb80e9831b65f4d375f6), basado en [VODKA de skuza](https://github.com/skuza-oss/vodka) y larp. [GNU GPL v3 o posterior](LICENSE) · [Créditos](README-RDNA.md#license-and-credits)
