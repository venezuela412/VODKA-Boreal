# VODKA RDNA para ONEXFLY Apex

Guía para Windows x64, Ryzen AI Max+ 395 y Radeon 8060S. Compilación experimental basada en [vodka-rdna 1.5.0-pre.2](https://github.com/VGLALALA/vodka-rdna/tree/d1d41b3c473be35acbacfb80e9831b65f4d375f6). **45 y 60 FPS son objetivos del limitador.** Falta medir la estabilidad en la consola con el juego. La tasa depende de la escena, la refrigeración, la potencia sostenida, el controlador y la presión de memoria.

## Primer arranque

1. Extrae el ZIP de Windows completo en una carpeta nueva y escribible. Conserva la versión anterior y haz copia de los datos y ajustes antes de cambiar de versión. Las dos instalaciones pueden compartir la configuración en `%APPDATA%\app.vglalala.vodka-rdna` o usar la carpeta de datos del juego. En una instalación existente, comprueba las rutas en el launcher.
2. Abre `vodka-launcher.exe`. Si pregunta qué núcleo utilizar, elige el `vodka.exe` incluido en esta misma carpeta. Elige la carpeta de tu copia del juego que contiene `MicrosoftGame.config`. Necesitarás acceso a Internet para los componentes que falten en la primera instalación. El paquete no contiene el juego. La interfaz requiere el [entorno de ejecución Microsoft Edge WebView2](https://developer.microsoft.com/microsoft-edge/webview2/). En el paquete compilado con LLVM MinGW, mantén la carpeta `webview2` que contiene el cargador del SDK de Microsoft junto a los ejecutables.
3. En **Ajustes → Gráficos → Perfil gráfico** selecciona **Portátil 45**. Es el perfil inicial si se detecta una Radeon 8060S y no había una selección guardada. Si vienes de otra versión, vuelve al modo automático y elige el perfil explícitamente. Comprueba que no tengas variables personalizadas que fuercen otro escalador o la generación de fotogramas.
4. Deja que termine la preparación de shaders. Evita juzgar el rendimiento durante la compilación inicial. Si aún no hay lista de pipelines, juega una vez, cierra normalmente y vuelve a preparar los shaders. Conserva la caché entre pasadas con el mismo controlador.
5. Regula la potencia con la utilidad de la Apex. Empieza por 40 W. Prueba después 55–65 W con alimentación y refrigeración adecuadas. Este launcher no cambia el TDP, el voltaje, las frecuencias, la BIOS, la reserva UMA ni los límites térmicos. Comprueba que la potencia elegida se mantiene durante la partida.

El launcher gráfico conserva el requisito del proyecto de AMD Adrenalin 26.11.2 o posterior. Si Windows no comunica una versión reconocible, la interfaz puede bloquear el inicio. Comprueba el controlador compatible con tu equipo en el fabricante. El núcleo requiere Direct3D 12, Shader Model 6.6, mesh shaders y trazado de rayos por hardware. El proyecto de origen recomienda al menos 8 GB de memoria gráfica. En una APU, CPU y GPU comparten memoria y ancho de banda. No sumes la reserva UMA a la RAM física ni fijes presupuestos de VRAM sin observar el uso real.

## Perfiles de prueba

| Opción | Portátil 45 | Portátil 60 |
|---|---|---|
| Potencia inicial orientativa | 40 W | 55–65 W |
| Límite y presupuesto por cuadro | 45 FPS · 22,22 ms | 60 FPS · 16,67 ms |
| Perfil y salida | Series S · 1280 × 720 | Series S · 1280 × 720 |
| FSR 3.1 | Equilibrado · 58 % por eje | Rendimiento · 50 % por eje |
| Distancia de dibujado | 60 % | 50 % |
| Peatones y tráfico | 50 % | 40 % |
| Texturas | Dos niveles menos | Dos niveles menos |
| Hilos de grabación de comandos del juego | 5 | 5 |
| Generación de fotogramas, renderizado neuronal y reconstrucción de rayos | Desactivados | Desactivados |

El coste visual de estas decisiones incluye menor nitidez, menos tráfico y aparición más cercana de objetos. La escala de FSR es la solicitada. El motor puede redondear las dimensiones internas. Se mantienen los límites automáticos del compilador AMD y los ajustes de mando, cámara y calibración. Desactiva temporalmente la interpolación del controlador, otros limitadores y las superposiciones de terceros durante las mediciones. Si se mantiene la fluidez, puedes probar 1600 × 900 con el mismo límite y comparar.

### PowerShell

En la carpeta extraída y con los scripts permitidos por tu equipo, sustituye la ruta de ejemplo. `play.ps1` recuerda la ruta en `play.txt`. Los ajustes de entorno del perfil duran solo esa ejecución.

```powershell
.\play.ps1 -Game 'D:\Juegos\MiCopia' -Handheld 45
.\play.ps1 -Handheld 60
.\play.ps1 -Handheld 45 -Resolution 1600x900
```

La ruta por PowerShell instala los shaders y los componentes de Direct3D y FSR que falten. La interfaz incluye además la comprobación de controlador y la preparación automática. Para una primera instalación usa la interfaz. Si una actualización del proyecto principal reemplaza los ejecutables, puede eliminar los perfiles de esta rama. Conserva el ZIP y usa el núcleo y la interfaz del mismo paquete.

## Cómo saber si mantiene el ritmo

Guarda en una zona exigente con tráfico y cierra el juego. Si solo usaste la interfaz, añade `-Game 'D:\Juegos\MiCopia'` a cada orden o ejecuta primero `play.ps1` como arriba. Elige un nombre de escena nuevo. `-Freeze` reemplaza la copia de datos de esa escena en el paquete de pruebas. `-Record` graba el mando hasta que cierres el juego. Para cada repetición se crea una copia temporal de la escena.

```powershell
.\test-route.ps1 -Pack D:\ApexPruebas -Scene ciudad -Freeze
.\test-route.ps1 -Pack D:\ApexPruebas -Scene ciudad -Handheld 45 -Record
```

Graba al menos dos minutos. En `D:\ApexPruebas\ciudad\route.txt`, añade la línea `w30 mark recorrido` en orden cronológico antes del primer evento posterior al segundo 30. Así se separan el arranque y el asentamiento del mundo de la parte comparable. Haz una pasada de calentamiento y tres medidas por combinación. Deja fija la potencia para comparar perfiles. Repite con otro límite de potencia y anota temperatura y vatios sostenidos.

```powershell
.\test-route.ps1 -Pack D:\ApexPruebas -Scene ciudad -Handheld 45 -Runs 3
.\test-route.ps1 -Pack D:\ApexPruebas -Scene ciudad -Handheld 60 -Runs 3
```

En `D:\ApexPruebas\results\<fecha-hora>\summary.csv` compara solo **recorrido** de pasadas completas. `AvgFps` es la media. `P99Ms` indica el tiempo que no supera el 99 % de los fotogramas. `Low1Fps` y `Low01Fps` son los recíprocos de P99 y P99,9. `Over45Pct` y `Over60Pct` cuentan qué porcentaje excedió 22 222 y 16 667 microsegundos. Son umbrales estrictos, sensibles a pequeñas desviaciones del limitador. `Over50ms` cuenta pausas de más de 50 ms y `LongestMs` es el peor intervalo. Los registros miden intervalos entre presentaciones, no latencia del panel.

Si 60 presenta pausas repetidas o P99 supera con claridad 22,22 ms, usa 45. Si ambos perfiles caen por debajo de 45, repite el mismo tramo a menor resolución. Si mejora poco, revisa las alertas de memoria, compilación, temperatura y CPU antes de reducir más la calidad. Un P99 cercano al objetivo no garantiza que todos los fotogramas lo cumplan.

Para analizar una captura existente sin abrir el juego, pasa su ruta al analizador.

```powershell
.\test-route.ps1 -Analyze '.\frametimes.txt' | Format-List
```

Para comparar con el temporizador anterior en la misma escena, añade `LARP_FRAME_WAITABLE_TIMER=0` en `ciudad\scene.ini`, repite la medición y retira la línea. Si el temporizador de Windows no está disponible se usa automáticamente la espera anterior.

## Diagnóstico y fuentes

- El [proyecto RDNA](https://github.com/VGLALALA/vodka-rdna#what-was-wrong-on-amd-and-what-changed) ya corrige problemas del compilador AMD, sincronización y diferencias entre grupos de ejecución de shaders. Mantiene desactivado el pase de cristales problemático en dispositivos sin validar. En su [prueba de escritorio](https://github.com/VGLALALA/vodka-rdna/blob/d1d41b3c473be35acbacfb80e9831b65f4d375f6/CHANGELOG.md#150-pre2--upstream-vodka-081-shader-gpu-passes-experimental-xess-6x-frame-generation-launcher-fixes), la RX 7900 XTX dio 53,4 FPS frente a 40,0 con VODKA 0.8.1. Es otra GPU, otra escena y otra configuración.
- La [estable 0.8.1](https://github.com/skuza-oss/vodka/releases/tag/v0.8.1) aporta el paquete compatible de 182 archivos. La [candidata 0.9.0-rc.4](https://github.com/skuza-oss/vodka/tree/v0.9.0-rc.4#requirements) declara soporte AMD experimental. Adaptamos el temporizador de alta resolución por hilo y redujimos el tramo de espera activa de 1,5 a 0,6 ms en esa ruta. No equivale a ganar 0,9 ms de GPU. Los [cambios de iluminación de 0.9](https://github.com/skuza-oss/vodka/blob/v0.9.0-rc.4/CHANGELOG.md) requieren cambios coordinados del traductor y los shaders. Por eso se valida el paquete local compatible antes de descargar.
- En la versión anterior, una carpeta de caché vacía podía impedir la preparación inicial. Al cambiar de perfil, el launcher consultaba el generador de fotogramas guardado antes de actualizar la configuración. La nueva ruta comprueba el contenido de la caché, calcula la selección antes de arrancar y desactiva también los componentes de presentación de FSR FG y XeSS FG en los perfiles portátiles bloqueados.
- Comparamos [vodka-radeon](https://github.com/JCLDEVER/vodka-radeon) para Windows, [vodka-linux-amd](https://github.com/Mhyster/vodka-linux-amd) para Mesa y Proton, [vodka-nomesh-lowspec](https://github.com/sazory28/vodka-nomesh-lowspec) para hardware con otras limitaciones y [tequila](https://github.com/recompdev/tequila). Se conserva la ruta Direct3D 12 nativa de RDNA. Las modificaciones experimentales de asignación de memoria y estructuras de ray tracing necesitan pruebas específicas en la 8060S.
