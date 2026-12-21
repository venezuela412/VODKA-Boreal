# VODKA Boreal para ONEXFLY Apex a 1080p y 1200p

Guía para Windows x64, Ryzen AI Max+ 395 y Radeon 8060S. Compilación experimental basada en [vodka-rdna 1.5.0-pre.2](https://github.com/VGLALALA/vodka-rdna/tree/d1d41b3c473be35acbacfb80e9831b65f4d375f6). **45 y 60 FPS son objetivos del limitador.** Falta medir la estabilidad en la consola con el juego. La tasa depende de la escena, la refrigeración, la potencia sostenida, el controlador y la presión de memoria.

## Primer arranque

1. Si sigues en la cola de la versión anterior, cancela la preparación y cierra el launcher anterior. Conserva la caché. Haz una copia de partidas y ajustes. Las instalaciones pueden compartir datos en `%APPDATA%\app.vglalala.vodka-rdna`.
2. Extrae el ZIP completo en una carpeta nueva con permiso de escritura. Abre `vodka-launcher.exe` y conserva `vodka.exe` y `webview2` a su lado. Necesitas [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) e Internet para los componentes que falten.
3. Pulsa **Elegir carpeta** y selecciona la que contiene `MicrosoftGame.config`. Si muestra una ruta anterior, confírmala o cámbiala.
4. Toca **Recomendado → Jugar**. La Radeon 8060S usa 1080p en 16:9 o 1200p en 16:10 si la pantalla lo admite. El límite inicial es 45 FPS. Comprueba que ninguna variable personalizada fuerce otro escalador o la generación de fotogramas.
5. Regula la potencia con la utilidad de la Apex. Empieza por 40 W. Prueba después 55–65 W con alimentación y refrigeración adecuadas. Este launcher no cambia el TDP, el voltaje, las frecuencias, la BIOS, la reserva UMA ni los límites térmicos. Comprueba que la potencia elegida se mantiene durante la partida.

El launcher gráfico conserva el requisito del proyecto de AMD Adrenalin 26.11.2 o posterior. Si Windows no comunica una versión reconocible, la interfaz puede bloquear el inicio. Comprueba el controlador compatible con tu equipo en el fabricante. El núcleo requiere Direct3D 12, Shader Model 6.6, mesh shaders y trazado de rayos por hardware. El proyecto de origen recomienda al menos 8 GB de memoria gráfica. En una APU, CPU y GPU comparten memoria y ancho de banda. No sumes la reserva UMA a la RAM física ni fijes presupuestos de VRAM sin observar el uso real.

## Qué perfil elegir

| Perfil | Salida solicitada | Tiempo por fotograma | Distancia de dibujado | Peatones y tráfico iniciales |
|---|---|---|---|---|
| **1080p · 45 FPS** | 1920 × 1080 | 22,22 ms | 50 % | 40 % |
| 1080p · 60 FPS | 1920 × 1080 | 16,67 ms | 40 % | 25 % |
| **1200p · 45 FPS** | 1920 × 1200 | 22,22 ms | 50 % | 40 % |
| 1200p · 60 FPS | 1920 × 1200 | 16,67 ms | 40 % | 25 % |

Elige la resolución que Windows recomienda para tu pantalla. 1080p corresponde a 16:9 y 1200p a 16:10. Los cuatro perfiles piden un píxel interno por píxel de salida. Si el panel tiene otras dimensiones, el sistema puede volver a escalar la imagen para mostrarla. 1200p procesa un 11,1 % más de píxeles que 1080p. No se puede deducir la diferencia de FPS solo con ese porcentaje.

Se usa el modo **Series X** del juego, con `upscaler=off`, `scaling_mode=1/1` y `taa=1`. TAA suaviza los bordes. Se desactivan la generación de fotogramas, el renderizado neuronal y la reconstrucción de rayos. Se mantienen cinco hilos de grabación de comandos, el trazado de rayos por hardware y las texturas dos niveles por debajo del ajuste original. Puede haber menos detalle en superficies, menos tráfico y objetos que aparecen más cerca. Los límites automáticos del compilador siguen activos si no hay una selección manual. Con los perfiles portátiles el launcher limita a ocho una selección superior de hilos de compilación.

La ruta de FSR en Series S limita las peticiones de escala nativa a dos tercios por una comprobación interna del juego. En Series X esa ruta redondea las dimensiones a bloques de 16, por lo que 1080 líneas pueden quedar en 1072. El perfil 1:1 usa el control de escala del propio juego. La resolución efectiva del renderizado aún requiere verificación en el dispositivo.

**Atención a 1200p.** El juego enumera 1080p entre sus modos originales. Para 1200p, el núcleo activa automáticamente el soporte 16:10 integrado de VI-Ultrawide. Deja apagado el interruptor de resolución automática ultrapanorámica. Si el ajuste de tamaño falla, el núcleo puede volver a 1920 × 1080. Busca `output 1920x1200 is not one of the title's sizes` en la salida o en el registro. Si aparece esa advertencia, usa 1080p y guarda el registro para revisar el motivo.

Los perfiles **Portátil 45** y **Portátil 60** también arrancan con Series X por defecto y usan 1280 × 720 con FSR 3.1. Boreal conserva tus selecciones manuales desde pre.2. Pulsa **Recomendado** para volver al modo automático. Desactiva temporalmente la interpolación del controlador, otros limitadores y las superposiciones de terceros cuando hagas las mediciones.

## Tirones en el mundo abierto

El contador de pipelines mide trabajo de compilación. Puede terminar y aun así haber caídas en cruces, persecuciones o escenas con mucha gente. La preparación rápida traduce shaders si falta una caché utilizable. Al entrar en el juego se priorizan los pipelines de cómputo y los gráficos usados antes. Otros pueden compilarse al aparecer por primera vez. Si cambias de versión o controlador, puede reconstruirse el índice de la caché. Si el registro muestra `pipelines: selective startup for lazy compilation`, se activó la ruta selectiva.

Durante la partida, el perfil portátil limita la compilación en segundo plano a dos trabajadores como máximo de forma predeterminada. Se mantiene la capacidad adicional para solicitudes en pantalla y para el arranque.

Boreal mide intervalos entre presentaciones durante el juego. En ventanas de dos segundos, si al menos un 20 % de los fotogramas supera el presupuesto en más de un 10 % y el intervalo medio lo supera en más de un 6 %, reduce la densidad ambiental un paso. Los niveles son 100 %, 80 %, 65 % y 50 % del valor de partida. A 45 FPS el ajuste del 40 % puede bajar hasta el 20 %. Para recuperar un paso se necesitan cuatro ventanas consecutivas con un máximo del 5 % de fotogramas tardíos y una media dentro del 2,5 % del tiempo objetivo.

El cambio solo afecta a los grupos de peatones y tráfico que reconoce el núcleo en esa versión del juego. En el registro, `Boreal: ambient population relative to preset` indica un cambio. Si aparece `population hooks incomplete`, ese grupo queda a cargo del juego. El ajuste conserva la resolución y los valores guardados. La cantidad visible de NPC puede tardar en cambiar. El coste de los efectos, las físicas y los personajes de misión puede seguir provocando caídas.

Para comparar, añade `-StaticProfile` a una pasada de `test-route.ps1` y repite la misma ruta sin esa opción. La pasada estática conserva el límite de FPS, la distancia y la densidad inicial. Desactiva la adaptación y devuelve al núcleo su límite habitual de compilación en segundo plano.

## PowerShell

En la carpeta extraída usa tu ruta del juego. `play.ps1` recuerda la ruta en `play.txt`. Con `-Native` el límite predeterminado es 45 FPS. Se rechazan combinaciones contradictorias con `-Handheld`, Series S u otro tamaño.

```powershell
.\play.ps1 -Game 'D:\Juegos\MiCopia' -Native 1080p
.\play.ps1 -Native 1080p -FrameRate 60
.\play.ps1 -Native 1200p -FrameRate 45
.\play.ps1 -Native 1200p -FrameRate 60
```

Cierra el juego antes de cambiar de perfil. Las variables del proceso solo duran esa ejecución. Dos parámetros se guardan en `7952987A\settings.ini` de la carpeta de datos porque el juego solo los lee de ese archivo. Son `scaling_mode` y `taa`. Si se modifica un archivo existente, el script conserva la primera versión en `settings.ini.before-native`. Para revertirlos, cierra el juego y recupera solo esas líneas de la copia. La interfaz escribe el perfil completo. El script de recorridos usa copias temporales de los datos.

En modo nativo el script instala los shaders y Direct3D si faltan. Para una primera instalación usa la interfaz, que comprueba el controlador y prepara automáticamente la caché. Los ejecutables de esta compilación local carecen de firma digital. Para las próximas versiones, activa **Actualizaciones → Instalar al abrir**. Mantén juntos los dos ejecutables de la misma versión y la carpeta `webview2`.

## Cómo saber si mantiene el ritmo

Guarda en una zona exigente con tráfico y cierra el juego. Si solo usaste la interfaz, añade `-Game 'D:\Juegos\MiCopia'` a cada orden o ejecuta primero `play.ps1` como arriba. Elige un nombre de escena nuevo. `-Freeze` reemplaza la copia de datos de esa escena en el paquete de pruebas. `-Record` graba el mando hasta que cierres el juego. Para cada repetición se crea una copia temporal de la escena.

```powershell
.\test-route.ps1 -Pack D:\ApexPruebas -Scene ciudad -Freeze
.\test-route.ps1 -Pack D:\ApexPruebas -Scene ciudad -Native 1080p -Record
```

Graba al menos dos minutos. En `D:\ApexPruebas\ciudad\route.txt`, añade la línea `w30 mark recorrido` en orden cronológico antes del primer evento posterior al segundo 30. Así se separan el arranque y el asentamiento del mundo de la parte comparable. Haz una pasada de calentamiento y tres medidas por combinación. Deja fija la potencia para comparar perfiles. Repite con otro límite de potencia y anota temperatura y vatios sostenidos.

```powershell
.\test-route.ps1 -Pack D:\ApexPruebas -Scene ciudad -Native 1080p -FrameRate 45 -Runs 3
.\test-route.ps1 -Pack D:\ApexPruebas -Scene ciudad -Native 1080p -FrameRate 60 -Runs 3
```

Para probar 1200p sustituye `-Native 1080p` por `-Native 1200p`. Al cambiar de 45 a 60 también cambia el detalle de la escena. Para aislar la potencia, compara siempre el mismo perfil. Si `scene.ini` fuerza otra resolución u otro límite, quita esa opción del archivo antes de volver a probar.

En `D:\ApexPruebas\results\<fecha-hora>\summary.csv` compara solo **recorrido** de pasadas completas. `AvgFps` es la media. `P99Ms` indica el tiempo que no supera el 99 % de los fotogramas. `Low1Fps` y `Low01Fps` son los recíprocos de P99 y P99,9. `Over45Pct` y `Over60Pct` cuentan qué porcentaje excedió 22 222 y 16 667 microsegundos. Son umbrales estrictos, sensibles a pequeñas desviaciones del limitador. `Over50ms` cuenta pausas de más de 50 ms y `LongestMs` es el peor intervalo. El CSV añade `LatePct` para el porcentaje que supera en más del 10 % el tiempo objetivo, `HitchesPerMin` para las pausas de más de 50 ms por minuto y `AdaptiveTarget` para el límite solicitado al ajuste dinámico. Un 0 indica la prueba estática. Los registros miden intervalos entre presentaciones.

Busca la línea `console        Xbox Series X` en la salida del núcleo. `Console` contiene la opción del launcher y `ReportedConsole` la que escribió el núcleo durante una prueba nativa. Si el CSV muestra `wrong console` o `console unconfirmed`, revisa `stdout.txt` antes de comparar el rendimiento.

El informe `compare.txt` solo promedia ejecuciones con `Result=done`. En el CSV, `NativeSettingsRead=True` confirma que el núcleo registró Series X, la escala 1/1, TAA, el escalador desactivado, la generación desactivada y la salida solicitada. Es una lectura de configuración. No mide el tamaño del búfer de la GPU. `Fallback=True` identifica el aviso de cambio de resolución. Las ejecuciones interrumpidas, sin tiempos, con registro de fallo, con cambio de resolución o sin confirmación de los ajustes nativos se conservan en el CSV y se excluyen del promedio. Si falta la confirmación, revisa `stdout.txt` y `log.txt` en la misma carpeta de la prueba.

Si 60 presenta pausas repetidas o P99 supera con claridad 22,22 ms, usa 45. Si 1200p cae por debajo de 45, repite a 1080p con el mismo límite de potencia. Si mejora poco, revisa las alertas de memoria, compilación, temperatura y CPU antes de reducir más la calidad. Un P99 cercano al objetivo no garantiza que todos los fotogramas lo cumplan.

Para analizar una captura existente sin abrir el juego, pasa su ruta al analizador.

```powershell
.\test-route.ps1 -Analyze '.\frametimes.txt' -FrameRate 45 | Format-List
```

Para comparar con el temporizador anterior en la misma escena, añade `LARP_FRAME_WAITABLE_TIMER=0` en `ciudad\scene.ini`, repite la medición y retira la línea. Si el temporizador de Windows no está disponible se usa automáticamente la espera anterior.

## Si el juego se cierra

1. Guarda los archivos de `logs` junto al launcher y el registro `crashes.log` si existe. En una ruta de prueba revisa también `summary.txt` y los dos archivos de salida. Evita compartir partidas o rutas personales.
2. Si el proceso termina con los códigos DXGI `0x887A0005`, `0x887A0006`, `0x887A0007` o `0x887A0020`, la interfaz intenta un arranque de recuperación al siguiente inicio. Desactiva la generación y Anti-Lag y habilita el diagnóstico automático si no había otra selección. En estos perfiles ya están desactivados ambos efectos.
3. Si la preparación se interrumpió, deja que el launcher vuelva a comprobar la caché. Examina la cabecera, los extremos del índice y una entrada reciente. No valida toda la caché en cada inicio. Una muestra inválida vuelve a habilitar la preparación sin borrar la carpeta desde el launcher. Si un fallo se repite en la misma escena, conserva los registros y evita repetir lanzamientos indefinidamente.

## Diagnóstico y fuentes

- El [proyecto RDNA](https://github.com/VGLALALA/vodka-rdna#what-was-wrong-on-amd-and-what-changed) ya corrige problemas del compilador AMD, sincronización y diferencias entre grupos de ejecución de shaders. Mantiene desactivado el pase de cristales problemático en dispositivos sin validar. En su [prueba de escritorio](https://github.com/VGLALALA/vodka-rdna/blob/d1d41b3c473be35acbacfb80e9831b65f4d375f6/CHANGELOG.md#150-pre2--upstream-vodka-081-shader-gpu-passes-experimental-xess-6x-frame-generation-launcher-fixes), la RX 7900 XTX dio 53,4 FPS frente a 40,0 con VODKA 0.8.1. Es otra GPU, otra escena y otra configuración.
- La [estable 0.8.1](https://github.com/skuza-oss/vodka/releases/tag/v0.8.1) aporta el paquete compatible de 182 archivos. La [candidata 0.9.0-rc.4](https://github.com/skuza-oss/vodka/tree/v0.9.0-rc.4#requirements) declara soporte AMD experimental. Adaptamos el temporizador de alta resolución por hilo y redujimos el tramo de espera activa de 1,5 a 0,6 ms en esa ruta. No equivale a ganar 0,9 ms de GPU. Los [cambios de iluminación de 0.9](https://github.com/skuza-oss/vodka/blob/v0.9.0-rc.4/CHANGELOG.md) requieren cambios coordinados del traductor y los shaders. Por eso se valida el paquete local compatible antes de descargar.
- En la versión anterior, una carpeta de caché vacía podía impedir la preparación inicial. Al cambiar de perfil, el launcher consultaba el generador de fotogramas guardado antes de actualizar la configuración. La nueva ruta comprueba el contenido de la caché, calcula la selección antes de arrancar y desactiva también los componentes de presentación de FSR FG y XeSS FG en los perfiles portátiles bloqueados.
- Comparamos [vodka-radeon](https://github.com/JCLDEVER/vodka-radeon) para Windows, [vodka-linux-amd](https://github.com/Mhyster/vodka-linux-amd) para Mesa y Proton, [vodka-nomesh-lowspec](https://github.com/sazory28/vodka-nomesh-lowspec) para hardware con otras limitaciones y [tequila](https://github.com/recompdev/tequila). Se conserva la ruta Direct3D 12 nativa de RDNA. Las modificaciones experimentales de asignación de memoria y estructuras de ray tracing necesitan pruebas específicas en la 8060S.
