# VODKA Boreal para portátiles AMD

Guía para Windows x64 con gráficos AMD Radeon, desde Ryzen Z1 Extreme hasta las APU con Radeon 8060S. Compilación experimental basada en [vodka-rdna 1.5.0-pre.2](https://github.com/VGLALALA/vodka-rdna/tree/d1d41b3c473be35acbacfb80e9831b65f4d375f6). **45, 50 y 60 FPS son objetivos del limitador.** Falta medir la estabilidad en la consola con el juego. La tasa depende de la escena, la refrigeración, la potencia sostenida, el controlador y la presión de memoria.

## Actualizar una instalación que ya funciona

Con el juego cerrado, pulsa la versión en la esquina inferior izquierda y elige **Buscar actualizaciones → Actualizar y reiniciar**. Conserva una copia de las partidas y de la carpeta `shader-replace` junto a los ejecutables. Esta carpeta contiene los 182 archivos de sustitución que Boreal verifica. La caché compilada es independiente.

GitHub [bloqueó los repositorios originales el 22 de diciembre](https://github.com/github/dmca/blob/master/2026/12/2026-12-22-take-two.md). El ZIP de Boreal se distribuye sin esos shaders. Si estrenas carpeta, puedes copiar tu propia carpeta verificada junto al nuevo launcher. Si falta el paquete y el servidor devuelve 404 o 451, la instalación puede quedar incompleta. Borrar la caché no resuelve ese error.

## Primer arranque

1. Si sigues en la cola de la versión anterior, cancela la preparación y cierra el launcher anterior. Conserva la caché. Haz una copia de partidas y ajustes. Las instalaciones pueden compartir datos en `%APPDATA%\app.vglalala.vodka-rdna`.
2. Extrae el ZIP completo en una carpeta nueva con permiso de escritura. Abre `vodka-launcher.exe` y conserva `vodka.exe` y `webview2` a su lado. Necesitas [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) e Internet para los componentes que falten.
3. Pulsa **Elegir carpeta** y selecciona la que contiene `MicrosoftGame.config`. Si muestra una ruta anterior, confírmala o cámbiala.
4. Pulsa **Jugar**. Comprueba el perfil que aplicó Boreal en **Ajustes → Gráficos**. Si tu instalación ya tenía cambios manuales y prefieres que el launcher decida, pulsa **Usar automático** una vez. Las variables personalizadas que fuerzan ajustes del juego pueden cambiar el resultado.
5. Regula la potencia en la utilidad del fabricante. Mantén el mismo perfil de energía y refrigeración durante cada comparación. Boreal no modifica el TDP, el voltaje, las frecuencias, la BIOS, la reserva UMA ni los límites térmicos.

## Perfil automático

Boreal lee el modo de la pantalla principal de Windows, la GPU que DXGI selecciona para el juego, la memoria física visible y los procesadores lógicos disponibles. Usa el presupuesto de memoria local de esa GPU. Si Windows no lo comunica, toma la memoria dedicada como referencia. Las reservas de distintas GPU se mantienen separadas.

Al arrancar y al pulsar **Jugar** o **Grabar y jugar** se comprueba la configuración completa. Si la segunda detección falla, se conserva la información del arranque. Un cambio de pantalla o de presupuesto puede modificar el perfil en la próxima partida. Si falla el guardado del nuevo perfil, se cancela ese lanzamiento. Los cambios manuales y el desbloqueo avanzado desactivan el ajuste automático. **Usar automático** lo recupera. Cada perfil del launcher guarda su elección.

| Condición | Decisión |
|---|---|
| Pantalla inferior a 1920 × 1080 o menos de 10 GiB de RAM visible | 720p y 45 FPS |
| Radeon 780M, 880M, 890M o Z1/Z2 Extreme con pantalla Full HD o superior | 1080p y 45 FPS |
| Radeon 8050S, 8060S o RDNA 4 | 1080p en 16:9 o 1200p en 16:10 si la pantalla lo admite |
| Grupo anterior con al menos 12 hilos, 23 GiB de RAM y 6 GiB de presupuesto local | 40–50 % de peatones y tráfico. Con al menos 7 GiB de presupuesto y un límite de 45 o 50 se usa distancia al 100 % |
| Con ese margen y pantalla de 50 Hz o de 99 Hz en adelante, salvo múltiplos de 45 Hz | Límite de 50 FPS con FSR Calidad. También se permiten 50 FPS si falta la frecuencia. En los demás casos se usan 45 |
| Con ese margen, 30 GiB de RAM y 11 GiB de presupuesto local o más | Texturas completas hasta 1200p |

En modos cercanos a un múltiplo de 45, como 89 o 179 Hz, se usa 45. La frecuencia nominal no confirma si hay refresco variable. En la selección automática, **FSR Calidad** a 1920 × 1200 parte de unos 1280 × 800. La tarjeta de Gráficos separa la salida de la resolución interna estimada. Para forzar renderizado nativo usa **TAA 1:1**.

Son reglas iniciales para equilibrar detalle y carga. Boreal no mide los vatios configurados ni prueba una escena para elegir el límite. El rendimiento real varía según la temperatura, la potencia disponible y la escena. El modo automático mantiene la generación de fotogramas del juego desactivada. AFMF se controla en Adrenalin.

![Perfil automático de ejemplo con información de hardware simulada](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.13/docs/boreal-ajustes.png)

**F10** abre el menú del launcher. Usa las pestañas **Ajustes**, **Mods**, **Partidas**, **Sistema** y **Registro**. Dentro de Ajustes, elige una categoría a la izquierda. Los perfiles manuales y el desbloqueo siguen disponibles debajo de la ficha de Gráficos. **Esc** o **B** vuelven al inicio desde el menú principal. Dentro del juego, F10 abre la barra lateral y F9 alterna el panel de rendimiento.

![Panel compacto con datos simulados](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.13/docs/boreal-f9.png)

## Grabar un informe

Pulsa **Grabar y jugar** al lado de **Jugar**. Elige una carpeta local con espacio libre. Si cancelas el selector, el juego queda cerrado. En las siguientes partidas basta con pulsar ese botón. **Carpeta de informes** cambia el destino. **Jugar** inicia una partida sin grabación.

Reproduce el problema y sal del juego. También puedes pulsar **Detener**. Si el juego se cierra inesperadamente, el launcher guarda los datos recibidos hasta ese momento. Déjalo abierto hasta que aparezca el resultado.

![Informe de ejemplo con datos simulados y botones para abrir la carpeta o copiar el resumen](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.13/docs/boreal-informe.png)

**Abrir carpeta** muestra el ZIP y el TXT del mismo nombre. **Copiar resumen** copia el texto al portapapeles. Para investigar una caída breve, adjunta el ZIP y añade la zona, lo que estabas haciendo, el minuto aproximado y los vatios configurados. Para comparar, pasa dos veces por el mismo cruce con los mismos ajustes. La captura incluye los tiempos de ambas pasadas aunque una pausa dure menos de un segundo.

| Archivo del ZIP | Contenido |
|---|---|
| `summary.txt` | Versión, hardware, controlador, ajustes iniciales, estado de salida y resumen de los fotogramas del mundo estimado |
| `frames.csv` | Intervalos de presentación en microsegundos, dibujo, esperas, creación de texturas, compilación y ajuste de peatones y tráfico |
| `system.csv` | Aproximadamente cada segundo, uso de CPU y del hilo más ocupado, GPU, memoria, compilaciones y últimas dimensiones conocidas del escalador |
| `events.csv` | Eventos reconocidos como la creación de FSR, los avisos de memoria o la pérdida del dispositivo gráfico |

Los tiempos empiezan al arrancar el núcleo del juego. Divide `elapsed_us` entre 1 000 000 para obtener segundos. Los eventos usan la última marca de tiempo disponible. Una casilla vacía indica que falta la medición. Un tamaño de escalado cero indica que aún se desconoce.

El TXT indica el **último escalado observado** si el núcleo registró las dimensiones. Si el juego descartó la salida solicitada, busca `output_fallback` en los eventos. Con TAA 1:1 puede faltar el dato de escalado. El informe no mide la resolución física del panel.

El resumen aparta la carga inicial mediante una estimación del estado del juego. Puede incluir menús o transiciones posteriores. P99 es el tiempo que no supera el 99 % de los intervalos. En las pausas de más de 50 ms se cuentan las esperas de GPU desde 4 ms, de pipelines desde 2 ms y la creación de texturas desde 4 ms. Pueden coincidir en un mismo fotograma. `population_pct` indica el ajuste respecto al perfil. El número real de NPC, las temperaturas y los vatios quedan fuera de la captura.

El informe se guarda localmente. Excluye vídeo, audio, pulsaciones, partidas, rutas personales, volcados y registros completos. Revisa el contenido antes de compartirlo. El botón **Zip logs** de los ajustes avanzados puede incluir datos privados. Para tirones usa **Grabar y jugar**.

**Informe parcial** señala muestras ausentes o descartadas, un límite de captura o un problema de escritura. Cada sesión admite dos millones de fotogramas (unas nueve horas a 60 FPS), 86 400 muestras del sistema y 20 000 eventos. Si falla la compresión o se interrumpe también el launcher, busca los archivos que hayan quedado en la subcarpeta `Boreal-…`. Con un corte de corriente, el disco lleno o una unidad desconectada se pueden perder datos.

## Mandos y actualización

En el juego, pulsa **View + R3** para ver los FPS o **View + Menu** para abrir los ajustes. Pulsa las dos teclas juntas. También puedes usar **F9** o **F10**. En el launcher entra en **Mods** o pulsa **Ctrl + M** para gestionar archivos con el juego cerrado.

En **Inicio**, pulsa **Y** para abrir **Ajustes**. Cambia de sección con **LB/RB** y de categoría con **LT/RT**. En **Avanzado**, abre **Grupos** con **Y** o **Detalles** con **X**. En el teclado en pantalla, **X** borra un carácter, **Y** aplica y **B** descarta la edición. Las ventanas para elegir archivos y carpetas siguen siendo las de Windows.

![Ajustes avanzados en el launcher](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.13/docs/boreal-avanzado.png)

Si ya usas el launcher en español, F9 y F10 aparecerán en español al iniciar el juego. Para cambiar el idioma abre [Ajustes → Lanzador → Idioma del lanzador](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.13/docs/boreal-idioma.png). Puedes elegir **Usar el idioma del sistema**. Esta selección sustituye al antiguo ajuste del panel y deja intacto el idioma del juego.

En **F10 → Avanzado**, selecciona una opción para leer su descripción a la derecha. En el launcher, usa [Detalles](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.13/docs/boreal-ayuda.png) para leer la misma explicación.

En **F10**, pulsa **LB/RB** para cambiar de pestaña, **Y** para pasar al grupo siguiente y la cruceta para elegir y cambiar valores. **A** confirma, **X** restablece el valor y **B** cierra el panel.

Para abrir F10 con el dedo, desliza hacia la derecha desde la esquina superior izquierda del juego. Recorre al menos un octavo de la ventana en menos de un segundo. Arrastra sobre los nombres de las opciones para desplazarte sin tocar sus valores. Si Windows intercepta el gesto, usa el atajo de mando.

![Panel avanzado del juego con métricas simuladas](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.13/docs/boreal-f10-advanced-es.png)

En pre.2 o posterior, pulsa la versión abajo a la izquierda, busca actualizaciones y selecciona **Actualizar y reiniciar**. Si prefieres extraer el ZIP en otra carpeta, conserva la anterior y comprueba **Ajustes → Lanzador → Carpetas**. Si ambas instalaciones usan las mismas rutas de datos y caché, deja los archivos en su sitio. El valor guardado puede apuntar a una carpeta `data` o `cache` dentro de la instalación antigua. En ese caso haz una copia fuera de ella y cambia la ruta antes de retirarla. Abre tu partida y comprueba que puedes guardar. La caché puede regenerarse con otra versión del núcleo o del controlador.

El launcher gráfico conserva el requisito del proyecto de AMD Adrenalin 26.11.2 o posterior. Si Windows no comunica una versión reconocible, la interfaz puede bloquear el inicio. Comprueba el controlador compatible con tu equipo en el fabricante. El núcleo requiere Direct3D 12, Shader Model 6.6, mesh shaders y trazado de rayos por hardware. El proyecto de origen recomienda al menos 8 GB de memoria gráfica. En una APU, CPU y GPU comparten memoria y ancho de banda. No sumes la reserva UMA a la RAM física ni fijes presupuestos de VRAM sin observar el uso real.

## Qué perfil elegir

| Perfil | Salida solicitada | Tiempo por fotograma | Distancia de dibujado | Peatones y tráfico en Auto al iniciar |
|---|---|---|---|---|
| **1080p · 45 FPS** | 1920 × 1080 | 22,22 ms | 50 % | 40 % |
| 1080p · 50 FPS | 1920 × 1080 | 20,00 ms | 40 % | 25 % |
| 1080p · 60 FPS | 1920 × 1080 | 16,67 ms | 40 % | 25 % |
| **1200p · 45 FPS** | 1920 × 1200 | 22,22 ms | 50 % | 40 % |
| 1200p · 50 FPS | 1920 × 1200 | 20,00 ms | 40 % | 25 % |
| 1200p · 60 FPS | 1920 × 1200 | 16,67 ms | 40 % | 25 % |

Las salidas de 1440p a 2400p mantienen los mismos valores de distancia automática y densidad inicial que 1080p para cada límite.

La tabla muestra los valores base cuando tanto distancia como población se dejan en Auto. El [perfil automático](#perfil-automático) puede sustituir ambos valores según el equipo.

### Memoria gráfica y 50 FPS

Para probar manualmente, elige **50**. Para comparar con 60, mantén la resolución, la distancia, las texturas y la potencia. Deja seleccionada la misma banda de densidad en ambas pasadas. A 50 FPS hay 20 ms para cada fotograma. En una pantalla sin refresco variable, 50 FPS pueden verse irregulares a 60 Hz. Si el panel lo admite, usa VRR o 100 Hz.

![Límite de 50 FPS en el selector. Ejemplo simulado con una salida de 1600p y Native AA](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.13/docs/boreal-50.png)

La protección se activa automáticamente según el presupuesto local de DXGI. Con 8 GiB de presupuesto deja un objetivo de 7680 MiB. Si Windows asigna 7 GiB, queda en 6720 MiB. El margen se reduce gradualmente hasta recuperar el comportamiento anterior a los 10 GiB. La reserva UMA de la BIOS no necesita cambios. El objetivo orienta al gestor de recursos y se puede superar.

En **Grabar y jugar**, el TXT resume los intervalos del mundo y las muestras de memoria de la sesión completa.

| Señal | Qué indica | Qué probar |
|---|---|---|
| P99 por encima de 22,22 ms | Más del 1 % de los intervalos puede superar el tiempo de 45 FPS | Compara el mismo recorrido a 50 y 60 con AFMF apagado |
| Margen de VRAM negativo y esperas de paginación | Windows registró uso superior al presupuesto y hubo esperas del controlador | Baja un nivel las texturas y repite |
| Presión de texturas de 0 a 4 | 0 deja la selección habitual. 4 aplica la máxima reducción automática | Comprueba si aumenta al entrar en zonas nuevas |
| GPU casi al 100 % y margen de memoria suficiente | La carga gráfica puede limitar la escena | Compara FSR Calidad con Equilibrado |
| Un hilo muy ocupado en cruces con tráfico | Posible límite de CPU | Usa distancia Auto y compara con una calle vacía |

En `system.csv`, `vram_target_mib` es el objetivo de memoria, `stream_pressure` el nivel de presión y `paging_stalls` un contador acumulado de esperas de paginación que duraron al menos un intervalo de 50 ms. Cada muestra llega aproximadamente una vez por segundo. Comprueba en qué segundo subió el contador. Una coincidencia con una pausa no prueba su causa.

Para aislar los cambios de memoria de pre.7, añade `LARP_BOREAL_VRAM=0` en las variables personalizadas, inicia otra partida y compara. Retira la variable para volver a la gestión automática.

### Comparar pre.7 y pre.8

El cambio de pre.8 afecta al trabajo de CPU al reorganizar la memoria de las texturas. Se activa al ejecutar ese proceso, sin cambiar la resolución, la distancia o el nivel de detalle. La variable anterior solo controla la política de memoria introducida en pre.7.

Para ver el efecto en el juego, fija la potencia, la resolución y el límite de 50 FPS. Calienta la caché en cada versión. Repite el mismo recorrido al menos tres veces con **Grabar y jugar**. Compara la mediana de P99 y las pausas de más de 50 ms por minuto. Si los resultados de cada versión varían más que la diferencia entre ellas, la comparación es inconcluyente. Los valores máximos de presión y paginación se refieren a toda la sesión y por sí solos no confirman que hubiera compactación.

### Subir la resolución

En **Resolución** elige la columna que coincida con tu pantalla y pulsa **Aplicar**. La vista previa muestra el tamaño estimado de renderizado, la salida pedida y la pantalla que detecta Windows.

![Selector de resolución con salida a 1600p y pantalla simulada a 1200p](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.13/docs/boreal-resolucion.png)

| Pantalla | Salida | Interna estimada con FSR Calidad | Interna con TAA 1:1 |
|---|---|---|---|
| 16:9 | 2560 × 1440 | 1712 × 960 | 2560 × 1440 |
| 16:10 | 2560 × 1600 | 1712 × 1072 | 2560 × 1600 |
| 16:9 | 3840 × 2160 | 2560 × 1440 | 3840 × 2160 |
| 16:10 | 3840 × 2400 | 2560 × 1600 | 3840 × 2400 |

Para probar más de 1200 líneas internas, empieza a 1440p o 1600p con **Imagen → Detalle nativo → Aplicar**. El botón selecciona FSR Native AA, texturas completas, distancia al 100 % y espera de geometría. Conserva el proveedor de FSR elegido. En las cuatro salidas de la tabla, las dos dimensiones son múltiplos de 16. **TAA 1:1** también permite comparar la misma resolución sin escalador.

La opción **150 %** amplía la distancia a costa de más trabajo de CPU y GPU. Si hay pausas, prueba primero distancia automática, después texturas medias y por último FSR Calidad. Cambia una opción por recorrido. **Usar automático** restablece el perfil calculado para tu equipo.

A 1600p nativos hay un 78 % más de píxeles que a 1200p. A 2400p hay cuatro veces más. Si la pantalla es de 1200p, una salida superior se reduce para caber en ella. Para comparar, usa el mismo límite de potencia, desactiva AFMF y deja calentar la caché antes de grabar.

### Ajustes de imagen

Los perfiles portátiles piden Series X con cinco hilos de grabación de comandos, trazado de rayos por hardware y generación de fotogramas desactivada. El launcher limita a ocho una selección manual superior de hilos de compilación. **Imagen** permite elegir la escala sin cambiar la salida.

![Opciones de imagen con la configuración de una Radeon 8060S simulada](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.13/docs/boreal-imagen.png)

| Renderizado | Escala por eje antes del redondeo | Para qué sirve |
|---|---|---|
| TAA 1:1 | 100 % | Comparación con el suavizado nativo del juego |
| FSR Native AA | 100 % | Antialiasing de FSR al mayor coste de estos modos FSR |
| FSR Ultra calidad | 77 % | Conservar más detalle con menor carga que Native AA |
| FSR Calidad | 66,7 % | Liberar más tiempo de GPU |
| Equilibrado / Rendimiento | 58 % / 50 % | Reducir carga de GPU a cambio de detalle fino |

FSR redondea las superficies a múltiplos de 16. Para pedir una relación exacta elige **TAA 1:1**. FSR usa RCAS con nitidez 0,2. Para evaluar nitidez compara letreros, vallas, pelo y movimiento de cámara en la misma escena. Si el límite lo pone la simulación de NPC, bajar la escala puede cambiar poco los FPS.

### Cómo se elige FSR

**Automático** pide, si hay memoria suficiente, la versión 4.x más reciente que ofrezca el SDK en las Radeon 8040S, 8050S, 8060S, 880M y 890M. Cuando el sistema solo informa de «AMD Radeon Graphics», Boreal busca un procesador Ryzen AI Max 300/400, Ryzen AI 9 300/400, Z2 Extreme o Z2 A. En una Radeon 780M o un Z1 Extreme deja la selección en **Auto**.

[AMD FSR SDK 2.4.0](https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/releases/tag/v2.4.0) incluye las versiones 4.1.2 y 3.1.6. Según [AMD](https://gpuopen.com/learn/amd-fsr-sdk-2-4-rx-6000-ryzen-apus/), una Radeon 8000S de la familia Ryzen AI Max ejecuta el modelo INT8 completo. Otras APU compatibles, como el Z2 Extreme, usan un modelo INT8 más ligero. El SDK selecciona el modelo. Los tiempos de cada uno dependen del equipo.

**Auto** usa el criterio del núcleo. Solicita 3.1 en Radeon anteriores a RDNA 4 y 4.x en las RX 9000 compatibles. Puedes elegir **FSR 4** manualmente en **Imagen**. En equipos sin compatibilidad identificada se marca como experimental. El paquete utiliza los componentes de AMD verificados por SHA-256. No incluye mods para cambiar el modelo.

Si el SDK enumera solo 3.1, se usa esa versión. Si rechaza 4 sin devolver un contexto y ofrece 3.1, el núcleo lo intenta de nuevo una vez. No hay recuperación automática de un reinicio del controlador o de errores posteriores durante el renderizado.

Abre **F10 → Gráficos → Versión de FSR** y busca **En uso**. El registro muestra el proveedor creado en `FSR: the title's upscaler context made`. El dato identifica la versión que devuelve el SDK. No distingue modelos internos ni garantiza el rendimiento.

![Panel F10 generado por el núcleo con datos simulados. Los FPS son de ejemplo.](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.13/docs/boreal-f10-es.png)

### Texturas y formato de pantalla

El perfil automático selecciona **Medias** con al menos 23 GiB de RAM y 4 GiB de presupuesto, o 16 GiB de RAM y 7 GiB de presupuesto. Con al menos 23 GiB de RAM y memoria gráfica desconocida también usa Medias. Si cumple las condiciones de **Completas**, aplica ese ajuste superior. Para el resto elige **Ligeras**.

**Pantallas 16:10.** En 1200p, 1600p y 2400p el núcleo activa el soporte de tamaño personalizado de VI-Ultrawide. Deja apagada la selección automática ultrapanorámica. Si falla el ajuste, el juego puede volver a un modo 16:9. Busca `is not one of the title's sizes` en el registro o usa **Grabar y jugar** y revisa el aviso de resolución en el TXT.

Desactiva temporalmente la interpolación del controlador, otros limitadores y las superposiciones de terceros cuando hagas las mediciones. Las variables personalizadas de lanzamiento pueden anular los valores del perfil.

## Tirones en el mundo abierto

### Destellos y objetos incompletos

Boreal da prioridad durante la carga a los pipelines de sombras que identifica el núcleo si hay margen de RAM, memoria comprometida y memoria gráfica. **Esperar a la geometría** está activo en Automático. Si el núcleo puede mantener activo el temporizador del juego, espera a que se compile la geometría pendiente en vez de omitir ese dibujo. Esa espera puede causar una pausa con la caché fría. Desactiva la opción para comparar.

Un destello blanco también puede tener otra causa. Repite el mismo giro de cámara con los mods desactivados, primero con TAA 1:1 y luego con FSR 3.1. Cambia una opción cada vez. Si ocurre con ambos, guarda el registro y anota la hora y el uso de VRAM. [Informar de un fallo](https://github.com/venezuela412/VODKA-Boreal/issues/new?template=bug_report.yml)

### Aviso de memoria

**Low Windows commit headroom** indica menos de 2 GiB de capacidad de memoria comprometida disponibles para el proceso según Windows. La capacidad depende de la RAM y del archivo de paginación. Comprueba **Administrador de tareas → Rendimiento → Memoria → Confirmada** y compara el uso con el límite. Si están cerca, cierra aplicaciones pesadas y revisa que el archivo de paginación pueda crecer y haya espacio libre en disco. La advertencia de VRAM usa un contador distinto.

### Mantener más peatones en la ciudad

Prueba **50 FPS** en **1920 × 1080** o **1920 × 1200**, con AFMF apagado. Para seleccionarlo a mano, abre **Imagen → Peatones y tráfico**, elige **40–50 %** y pulsa **Aplicar**. Para conservar el detalle, mantén tu distancia y texturas habituales. Empieza con **TAA 1:1** si buscas renderizado nativo. Si la GPU se satura, compara **FSR 3.1 Calidad** y **FSR 4 Calidad** en el mismo cruce. Ambos reconstruyen la imagen a partir de menos píxeles. Verifica qué versión se ejecuta en **F10**.

| Ajuste | Densidad inicial | Pasos ante carga sostenida |
|---|---|---|
| Auto con límite de 45 | 40 % | 32 %, 26 %, 20 % |
| Auto con límite de 50 o 60 | 25 % | 20 %, 16,25 %, 12,5 % |
| 40–50 % | 50 % | 45 %, 40 % |
| 60–75 % | 75 % | 67,5 %, 60 % |

Son factores de aparición de tráfico y peatones ambientales. La cantidad visible depende del juego. En las dos opciones nuevas, si mantienes 48 FPS con un límite de 60, Boreal deja la densidad como está. Solo intenta bajarla cuando detecta retrasos sostenidos respecto a 45 FPS. Con un límite de 50 o 60, recuperar un paso requiere unos 49 FPS estables durante al menos ocho segundos. Mantener más tráfico puede bajar los FPS si la CPU ya va al límite.

**Grabar y jugar** incluye `hardware_auto`, `display_hz`, `dxgi_local_budget_mib` y `population_preset` en el TXT. En `frames.csv`, `population_pct` es el porcentaje de la base elegida. Por ejemplo, 80 con una base del 50 % equivale al 40 %. La opción **Auto** de esta fila usa la densidad base del límite de FPS. Es independiente del botón **Usar automático** de Inicio.

### Escenas con mucho tráfico

El contador de pipelines mide trabajo de compilación. Puede terminar y aun así haber caídas en cruces, persecuciones o escenas con mucha gente. La preparación rápida traduce shaders si falta una caché utilizable. Al entrar en el juego se priorizan los pipelines de cómputo y los gráficos usados antes. Otros pueden compilarse al aparecer por primera vez. Si cambias de versión o controlador, puede reconstruirse el índice de la caché. Si el registro muestra `pipelines: selective startup for lazy compilation`, se activó la ruta selectiva.

Durante la partida, el perfil portátil limita la compilación en segundo plano a dos trabajadores como máximo de forma predeterminada. Se mantiene la capacidad adicional para solicitudes en pantalla y para el arranque.

En Auto a 50 y 60 FPS, Boreal busca caídas sostenidas en ventanas de medio segundo. Ante una caída fuerte puede actuar tras la primera ventana. Si el retraso es moderado necesita dos seguidas. La vía rápida requiere al menos 12 fotogramas por ventana y un 40 % de ellos con más de un 5 % de retraso. Se suspende si la GPU marca al menos un 95 % de ocupación en la mitad o más de las muestras.

A 45, 50 y 60 FPS también se evalúan ventanas de dos segundos. El mismo umbral de saturación de GPU suspende los recortes en estas ventanas. Si una espera de pipelines alcanza 2 ms o la creación de texturas alcanza 4 ms, esa muestra cuenta como neutra. Con un 20 % o más de esas muestras se evita reducir la población en esa ventana. Son señales aproximadas. El ajuste no identifica por sí solo si la CPU limita el juego.

En Auto, cada paso aplica el 100 %, 80 %, 65 % o 50 % de la densidad inicial. A 50 o 60 FPS se parte del 25 % y se puede llegar al 12,5 %. A 45 FPS se pasa del 40 % al 20 %. Boreal espera cuatro ventanas estables de dos segundos antes de recuperar un paso.

Desde pre.9, si vuelve a bajar ese paso antes de cuatro segundos, el siguiente intento necesita ocho ventanas estables (unos 16 segundos). Otro intento fallido eleva la espera a 16 ventanas (unos 32 segundos). Al mantener el nuevo nivel durante cuatro segundos se recupera el plazo normal. Una pantalla de carga, un intervalo de más de 200 ms o un cambio de límite borran el historial de reintentos. La densidad puede permanecer reducida más tiempo al salir del cruce.

En la primera ventana de dos segundos después de una bajada, Boreal comprueba si aún hay retrasos en los últimos 500 ms antes de volver a bajar. Con el límite de 45 FPS, también responde si al menos tres de cada cuatro muestras superan el presupuesto en más de un 1,5 % sin saturación de GPU ni espera de recursos y el coste medio calculado supera ese mismo umbral. Esta condición cubre intervalos sostenidos de 23 ms. En Auto a 50 y 60 se conservan los umbrales anteriores. En todos los perfiles se exige al menos una muestra tardía que no esté marcada por la GPU ni por carga de recursos.

El cambio solo afecta a los grupos de peatones y tráfico que reconoce el núcleo en esa versión del juego. En el registro, `Boreal: ambient population relative to preset` indica un cambio. Si aparece `population hooks incomplete`, ese grupo queda a cargo del juego. El ajuste conserva la resolución y los valores guardados. La cantidad visible de NPC puede tardar en cambiar. El coste de los efectos, las físicas y los personajes de misión puede seguir provocando caídas.

### Comparar pre.8 y pre.9

Usa el mismo límite de potencia, FSR y resolución en ambas versiones. Prueba primero 50 FPS con AFMF apagado. Tras calentar la caché, pulsa **Grabar y jugar** y recorre una zona con tráfico durante dos minutos. Continúa por una zona tranquila durante otro minuto. Repite el recorrido tres veces en cada versión. Deja los ajustes de densidad y distancia sin cambios.

Compara el P99, los intervalos por encima de 22,22 ms y las pausas de más de 50 ms por minuto. En `frames.csv`, los cambios de `population_pct` muestran cuándo intervino Boreal. Un valor de 80 equivale al 80 % del perfil configurado. Fíjate también en cuánto tarda en volver a 100 tras salir de la zona. La cantidad real de vehículos sigue dependiendo del juego.

### Analizar un registro

Para leer un `launcher.log` anterior, usa el script incluido. Para una sesión nueva, pulsa **Grabar y jugar**.

Abre la carpeta de registros desde el launcher. En PowerShell, desde la carpeta extraída, sustituye la ruta por la de tu archivo.

```powershell
.\test-route.ps1 -AnalyzeLog 'D:\Registros\launcher.log' | Format-List
```

`LoggedHitches` cuenta los avisos del núcleo, cuyo umbral predeterminado es 65 ms. `LongestLoggedMs` indica el más largo. `WithPipelineWait`, `WithTextureCreation` y `WithGpuWait` cuentan avisos con al menos 2 ms de espera de pipelines, 4 ms de creación de texturas o 4 ms de espera de GPU. Pueden coincidir en un mismo fotograma. Evita sumar las tres columnas.

`PopulationChanges` cuenta cambios de densidad y `LowestLoggedPercent` indica el porcentaje mínimo registrado respecto al perfil. `CrowdHookWarnings` y `TrafficHookWarnings` avisan de controles incompletos para esa versión del juego. El análisis lee todo el archivo, que puede contener varias sesiones. Para compartir el resumen basta con copiar los contadores.

## PowerShell

En la carpeta extraída usa tu ruta del juego. `play.ps1` recuerda la ruta en `play.txt`. Con `-Native` el límite predeterminado es 45 FPS. Se rechazan combinaciones contradictorias con `-Handheld`, Series S u otro tamaño.

```powershell
.\play.ps1 -Game 'D:\Juegos\MiCopia' -Native 1080p
.\play.ps1 -Native 1080p -FrameRate 50
.\play.ps1 -Native 1080p -FrameRate 60
.\play.ps1 -Native 1200p -FrameRate 45
.\play.ps1 -Native 1200p -FrameRate 60
.\play.ps1 -Native 1440p -FrameRate 45
.\play.ps1 -Native 1600p -FrameRate 45
```

Cierra el juego antes de cambiar de perfil. Las variables del proceso solo duran esa ejecución. Dos parámetros se guardan en `7952987A\settings.ini` de la carpeta de datos porque el juego solo los lee de ese archivo. Son `scaling_mode` y `taa`. Si se modifica un archivo existente, el script conserva la primera versión en `settings.ini.before-native`. Para revertirlos, cierra el juego y recupera solo esas líneas de la copia. La interfaz escribe el perfil completo. El script de recorridos usa copias temporales de los datos.

En modo nativo el script instala los shaders y Direct3D si faltan. Para una primera instalación usa la interfaz, que comprueba el controlador y prepara automáticamente la caché. Los ejecutables de esta compilación local carecen de firma digital. Para las próximas versiones, activa **Actualizaciones → Instalar al abrir**. Mantén juntos los dos ejecutables de la misma versión y la carpeta `webview2`.

## Cómo saber si mantiene el ritmo

Guarda en una zona exigente con tráfico y cierra el juego. Si solo usaste la interfaz, añade `-Game 'D:\Juegos\MiCopia'` a cada orden o ejecuta primero `play.ps1` como arriba. Elige un nombre de escena nuevo. `-Freeze` reemplaza la copia de datos de esa escena en el paquete de pruebas. `-Record` graba el mando hasta que cierres el juego. Para cada repetición se crea una copia temporal de la escena.

```powershell
.\test-route.ps1 -Pack D:\BorealPruebas -Scene ciudad -Freeze
.\test-route.ps1 -Pack D:\BorealPruebas -Scene ciudad -Native 1080p -Record
```

Graba al menos dos minutos. En `D:\BorealPruebas\ciudad\route.txt`, añade la línea `w30 mark recorrido` en orden cronológico antes del primer evento posterior al segundo 30. Así se separan el arranque y el asentamiento del mundo de la parte comparable. Haz una pasada de calentamiento y tres medidas por combinación. Deja fija la potencia para comparar perfiles. Repite con otro límite de potencia y anota temperatura y vatios sostenidos.

```powershell
.\test-route.ps1 -Pack D:\BorealPruebas -Scene ciudad -Native 1080p -FrameRate 45 -Runs 3
.\test-route.ps1 -Pack D:\BorealPruebas -Scene ciudad -Native 1080p -FrameRate 60 -Runs 3
```

En ambos scripts, `-Native` admite `1080p`, `1200p`, `1440p`, `1600p`, `2160p` y `2400p`. Esta opción usa TAA 1:1 y la distancia y texturas del perfil de prueba. Para medir FSR Native AA a 1600p usa `-Fsr 4 -FsrMode NativeAA -Resolution 2560x1600` en `test-route.ps1` y retira `-Native`. Al cambiar de 45 a 50 o 60 también cambia el detalle de la escena. Para aislar la potencia, compara siempre el mismo perfil. Si `scene.ini` fuerza otra resolución u otro límite, quita esa opción del archivo antes de volver a probar.

En `D:\BorealPruebas\results\<fecha-hora>\summary.csv` compara solo **recorrido** de pasadas completas. `AvgFps` es la media. `P99Ms` indica el tiempo que no supera el 99 % de los fotogramas. `Low1Fps` y `Low01Fps` son los recíprocos de P99 y P99,9. `Over45Pct`, `Over50Pct` y `Over60Pct` cuentan qué porcentaje excedió 22 222, 20 000 y 16 667 microsegundos. Son umbrales estrictos, sensibles a pequeñas desviaciones del limitador. `Over50ms` cuenta pausas de más de 50 ms y `LongestMs` es el peor intervalo. El CSV añade `LatePct` para el porcentaje que supera en más del 10 % el tiempo objetivo, `HitchesPerMin` para las pausas de más de 50 ms por minuto y `AdaptiveTarget` para el límite solicitado al ajuste dinámico. Un 0 indica la prueba estática. Los registros miden intervalos entre presentaciones.

Busca la línea `console        Xbox Series X` en la salida del núcleo. `Console` contiene la opción del launcher y `ReportedConsole` la que escribió el núcleo durante una prueba nativa. Si el CSV muestra `wrong console` o `console unconfirmed`, revisa `stdout.txt` antes de comparar el rendimiento.

El informe `compare.txt` solo promedia ejecuciones con `Result=done`. En el CSV, `NativeSettingsRead=True` confirma que el núcleo registró Series X, la escala 1/1, TAA, el escalador desactivado, la generación desactivada y la salida solicitada. Es una lectura de configuración. No mide el tamaño del búfer de la GPU. `Fallback=True` identifica el aviso de cambio de resolución. Las ejecuciones interrumpidas, sin tiempos, con registro de fallo, con cambio de resolución o sin confirmación de los ajustes nativos se conservan en el CSV y se excluyen del promedio. Si falta la confirmación, revisa `stdout.txt` y `log.txt` en la misma carpeta de la prueba.

Si 60 presenta pausas repetidas o P99 supera con claridad 22,22 ms, usa 45. Si 1200p cae por debajo de 45, repite a 1080p con el mismo límite de potencia. Si mejora poco, revisa las alertas de memoria, compilación, temperatura y CPU antes de reducir más la calidad. Un P99 cercano al objetivo no garantiza que todos los fotogramas lo cumplan.

### Comparar la densidad de población

Con la ruta anterior ya grabada, usa la misma potencia y desactiva AFMF en Adrenalin. Ejecuta las dos series seguidas. Solo cambia el ajuste automático de población. Ambas limitan a dos los trabajadores de compilación en segundo plano durante la partida.

```powershell
.\test-route.ps1 -Pack D:\BorealPruebas -Scene ciudad -Native 1080p -FrameRate 60 -Population Fixed -Runs 3
.\test-route.ps1 -Pack D:\BorealPruebas -Scene ciudad -Native 1080p -FrameRate 60 -Population Adaptive -Runs 3
```

En `compare.txt`, comprueba que `Workers` y `PrevWorkers` sean 2. Compara `P99Ms`, `Low1Fps` y `HitchesPerMin` con la tanda anterior. Revisa `PopulationChanges` y los avisos de cada `summary.txt` antes de atribuir una diferencia a los NPC. Para una prueba con escalado, sustituye `-Native 1080p` en ambas órdenes por `-Fsr 4 -FsrMode Quality -TextureDrop 1` si F10 confirma FSR 4. La opción antigua `-StaticProfile` también cambia la política de compilación, por eso se usa por separado.

Para medir las opciones nuevas usa `-Population Keep50` (40–50 %) o `-Population Keep75` (60–75 %). Estos dos ejemplos mantienen el mismo escalador, texturas completas y perfil de población. Cambia la resolución a 1920x1080 en ambas órdenes si tu pantalla es 16:9.

```powershell
.\test-route.ps1 -Pack D:\BorealPruebas -Scene ciudad -Resolution 1920x1200 -FrameRate 50 -Fsr 3.1 -FsrMode Quality -TextureDrop 0 -Population Keep50 -Runs 3
.\test-route.ps1 -Pack D:\BorealPruebas -Scene ciudad -Resolution 1920x1200 -FrameRate 60 -Fsr 3.1 -FsrMode Quality -TextureDrop 0 -Population Keep50 -Runs 3
```

Compara `P99Ms`, `Over45Pct` y `HitchesPerMin` en `summary.csv`. El umbral de `LatePct` cambia con el límite de FPS. Para comparar dos límites distintos conviene usar el mismo umbral de 22,22 ms en ambos.

### Comparar FSR 3.1 y 4 sin generar fotogramas

Instala FSR desde el launcher y usa la misma escena congelada y el mismo recorrido. Para comparar el coste del escalador, mantén la densidad fija con `-StaticProfile`. Usa un límite que permita ver diferencias y repite después de calentar la caché.

```powershell
.\test-route.ps1 -Pack D:\BorealPruebas -Scene ciudad -Fsr 3.1 -FsrMode UltraQuality -Resolution 1920x1080 -FrameRate 60 -TextureDrop 1 -StaticProfile -Runs 3
.\test-route.ps1 -Pack D:\BorealPruebas -Scene ciudad -Fsr 4   -FsrMode UltraQuality -Resolution 1920x1080 -FrameRate 60 -TextureDrop 1 -StaticProfile -Runs 3
```

El parámetro `-TextureDrop` acepta `0` para texturas completas, `1` para medias y `2` para ligeras. `-FsrMode` admite `NativeAA`, `UltraQuality`, `Quality`, `Balanced` o `Performance`. Ambos comandos solicitan Series X, RCAS 0,2, espera de geometría y generación de fotogramas desactivada.

En `summary.csv`, compara `FsrRequested` con `FsrRunning`. El script lee el proveedor del contexto creado. Excluye del promedio las pasadas con proveedor distinto, desconocido o cambiante, errores de FSR y configuraciones sin confirmar. Un resultado válido confirma lo que indica el registro. Comprueba visualmente la calidad en movimiento. Elige la opción con menos pausas y menor P99 que conserve el detalle que necesitas.

Para analizar una captura existente sin abrir el juego, pasa su ruta al analizador.

```powershell
.\test-route.ps1 -Analyze '.\frametimes.txt' -FrameRate 45 | Format-List
```

Para comparar con el temporizador anterior en la misma escena, añade `LARP_FRAME_WAITABLE_TIMER=0` en `ciudad\scene.ini`, repite la medición y retira la línea. Si el temporizador de Windows no está disponible se usa automáticamente la espera anterior.

## Si el juego se cierra

1. Si usaste **Grabar y jugar**, busca el código de salida en el TXT. Conserva los archivos de `logs` y `crashes.log` en tu equipo si necesitas investigar el cierre. En una ruta de prueba revisa también `summary.txt` y los dos archivos de salida. Evita compartir partidas o rutas personales.
2. Si el proceso termina con los códigos DXGI `0x887A0005`, `0x887A0006`, `0x887A0007` o `0x887A0020`, la interfaz intenta un arranque de recuperación al siguiente inicio. Desactiva la generación y Anti-Lag y habilita el diagnóstico automático si no había otra selección. En estos perfiles ya están desactivados ambos efectos.
3. Si la preparación se interrumpió, deja que el launcher vuelva a comprobar la caché. Examina la cabecera, los extremos del índice y una entrada reciente. No valida toda la caché en cada inicio. Una muestra inválida vuelve a habilitar la preparación sin borrar la carpeta desde el launcher. Si un fallo se repite en la misma escena, conserva los registros y evita repetir lanzamientos indefinidamente.

## Diagnóstico y fuentes

Consulta las [notas de validación de pre.13](VALIDACION.md) para ver las referencias recientes y las pruebas. Los enlaces históricos a los repositorios originales pueden estar bloqueados.

- El [proyecto RDNA](https://github.com/VGLALALA/vodka-rdna#what-was-wrong-on-amd-and-what-changed) ya corrige problemas del compilador AMD, sincronización y diferencias entre grupos de ejecución de shaders. Mantiene desactivado el pase de cristales problemático en dispositivos sin validar. En su [prueba de escritorio](https://github.com/VGLALALA/vodka-rdna/blob/d1d41b3c473be35acbacfb80e9831b65f4d375f6/CHANGELOG.md#150-pre2--upstream-vodka-081-shader-gpu-passes-experimental-xess-6x-frame-generation-launcher-fixes), la RX 7900 XTX dio 53,4 FPS frente a 40,0 con VODKA 0.8.1. Es otra GPU, otra escena y otra configuración.
- La [estable 0.8.1](https://github.com/skuza-oss/vodka/releases/tag/v0.8.1) aporta el paquete compatible de 182 archivos. La [candidata 0.9.0-rc.4](https://github.com/skuza-oss/vodka/tree/v0.9.0-rc.4#requirements) declara soporte AMD experimental. Adaptamos el temporizador de alta resolución por hilo y redujimos el tramo de espera activa de 1,5 a 0,6 ms en esa ruta. No equivale a ganar 0,9 ms de GPU. Los [cambios de iluminación de 0.9](https://github.com/skuza-oss/vodka/blob/v0.9.0-rc.4/CHANGELOG.md) requieren cambios coordinados del traductor y los shaders. Por eso se valida el paquete local compatible antes de descargar.
- En la versión anterior, una carpeta de caché vacía podía impedir la preparación inicial. Al cambiar de perfil, el launcher consultaba el generador de fotogramas guardado antes de actualizar la configuración. La nueva ruta comprueba el contenido de la caché, calcula la selección antes de arrancar y desactiva también los componentes de presentación de FSR FG y XeSS FG en los perfiles portátiles bloqueados.
- Comparamos [vodka-radeon](https://github.com/JCLDEVER/vodka-radeon) para Windows, [vodka-linux-amd](https://github.com/Mhyster/vodka-linux-amd) para Mesa y Proton, [vodka-nomesh-lowspec](https://github.com/sazory28/vodka-nomesh-lowspec) para hardware con otras limitaciones y [tequila](https://github.com/recompdev/tequila). Se conserva la ruta Direct3D 12 nativa de RDNA. Las modificaciones experimentales de asignación de memoria y estructuras de ray tracing necesitan pruebas específicas en la 8060S.
