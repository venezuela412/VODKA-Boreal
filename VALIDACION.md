# Validación de VODKA Boreal 1.0.0-pre.13

## Español en F9 y F10

Se recorrieron los 81 ajustes experimentales de Avanzado en la interfaz compilada en Chromium con respuestas simuladas de Windows. Se comparó cada nombre y su texto de Detalles con el catálogo que usa F10. Se comprobaron el español automático de Venezuela, español e inglés explícitos y chino automático. Se conservó la preferencia de portugués para el juego aunque un perfil guardara un idioma distinto para el panel.

Se generaron las vistas de Gráficos y Avanzado con el renderizador de F10 y datos de ejemplo. Se verificó el ajuste de línea de los títulos y las descripciones de 139 opciones del catálogo y 35 asignaciones de teclas con el ancho de la ficha de ayuda. Dos opciones del catálogo solo están disponibles por archivo.

Pasaron las 361 pruebas de JavaScript. En [Windows con MSVC](https://github.com/venezuela412/VODKA-Boreal/actions/runs/52021076076) pasaron 446 pruebas del launcher, 52 del panel, 34 del control de fotogramas y una del gesto táctil. La prueba de uniones NTFS también pasó por separado. La otra prueba omitida es un auxiliar que se ejecuta en un proceso hijo.

Queda pendiente comprobar los menús durante una partida en una portátil AMD. Los mensajes externos de Windows, del controlador o de una biblioteca pueden conservar su idioma original.

## Mando y pantalla táctil

Resultados de la versión pre.12.

Se probó la interfaz compilada en Chromium con respuestas simuladas de Windows, eventos táctiles y entradas de mando simuladas. Se recorrieron las cinco secciones en cinco tamaños de ventana y las seis categorías de Ajustes entre 820 × 520 y 1600 × 900. Se comprobó el cambio de sección y categoría, el salto a grupos, la ayuda, la validación y cancelación de números, la reasignación de teclas y el teclado en pantalla. Se creó un perfil al tacto y se renombró con el mando tras cancelar una edición. En Calidad de imagen se comprobó que Aplicar y Cancelar caben a 820 × 520 en español e inglés.

El launcher pasó 360 pruebas de JavaScript. En [Windows con MSVC](https://github.com/venezuela412/VODKA-Boreal/actions/runs/52017668237) pasaron 444 pruebas del launcher, 51 del panel, 34 del control de fotogramas y una de reconocimiento del gesto. Se ejecutó por separado la prueba de uniones NTFS y pasó. La otra prueba omitida es un auxiliar que se ejecuta en un proceso hijo.

**Pendiente en hardware real.** Abrir y cerrar F10 con un dedo y con mando, comprobar que el juego recupera la entrada y medir el tiempo de fotograma. El gesto depende de que Windows entregue a la ventana los eventos del contacto principal. Las capturas usan datos simulados y esta versión conserva el perfil gráfico de pre.11.

## Perfil y menús de Boreal

Resultados de la versión pre.11.

**Falta medir los FPS y los tirones con el juego en una portátil AMD.** El modo automático usa reglas de hardware. No mide la potencia sostenida ni ejecuta una escena de prueba. Los valores que aparecen en las capturas son simulados.

Se probó el launcher compilado en Chromium con respuestas simuladas de Windows. Con una Radeon 8060S, 64 GiB de RAM, 13 GiB de presupuesto gráfico y una pantalla de 1920 × 1200 a 120 Hz, eligió 50 FPS, FSR Calidad y texturas completas. Al reducir el presupuesto a 8 GiB pasó a texturas medias. Al cambiar a 1920 × 1080 y 90 Hz cambió la salida y el límite a 45 FPS. Se verificó que el launcher conserva los perfiles manuales de pre.10, evita escrituras repetidas y cancela el inicio si no puede guardar un cambio.

Se revisaron las secciones de la interfaz en español e inglés en cinco tamaños de ventana entre 820 × 520 y 1600 × 900. Se usaron teclado y eventos de mando simulados. Las imágenes de los paneles F9 y F10 proceden del renderizador de prueba. Queda por comprobar la lectura del mando físico y la presentación sobre el juego.

- Pasaron 359 pruebas de la interfaz.
- En [Windows x64](https://github.com/venezuela412/VODKA-Boreal/actions/runs/52012240098) pasaron 444 pruebas del launcher, 49 de los paneles y 34 del control de fotogramas. De las dos pruebas omitidas en la tanda del launcher se ejecutó por separado la de carpetas duplicadas mediante una unión NTFS y pasó. La otra es una prueba auxiliar que el propio test de búsqueda de DLL ejecuta en otro proceso.

[Ajustes](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.11/docs/boreal-ajustes.png) · [Menú F10](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.11/docs/boreal-f10.png) · [Panel F9](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.11/docs/boreal-f9.png)

## Qué cambia en pre.10

**Los FPS en el juego siguen sin medir.** Con el límite de 60 FPS, Auto intenta acercarse a 16,67 ms por fotograma. Por eso puede quitar tráfico incluso cuando el juego mantiene 48 FPS. Con **40–50 %** o **60–75 %**, Boreal mantiene el límite que elijas y usa 22,22 ms como referencia para decidir cuándo reducir la población. La distancia de dibujado, las texturas y el escalador se mantienen durante la partida. Conservar más NPC puede empeorar los mínimos si la CPU ya está saturada.

Las pruebas pasaron 1.800 intervalos constantes por combinación de límite y duración. Ninguno de los seis ritmos entre 16,667 y 22,223 ms provocó un recorte con las opciones nuevas. A 32 ms sostenidos sin señales de saturación de GPU ni esperas de recursos, el controlador bajó del 100 % al 90 % y luego al 80 % de la base elegida. Una base del 50 % equivale así a 50, 45 y 40 %. Se comprobó también la recuperación. Estas pruebas alimentan al controlador con intervalos conocidos. La cantidad de NPC en pantalla y su coste quedan fuera de la prueba.

## Qué ocurrió a 60 FPS en pre.9

La comparación con pre.8 sumaba **la duración completa de los intervalos mayores de 22.223 µs** en cada ruta de 180 segundos. Se repitieron los 350 casos a 60 FPS con contadores en microsegundos. Cada intervalo lento se asignó a una sola rama del simulador, en orden de prioridad.

| Origen en el modelo | Pre.8 por ruta | Pre.9 por ruta | Diferencia media |
|---|---:|---:|---:|
| Carga periódica de recursos | 886,140 ms | 883,980 ms | −2,160 ms |
| Saturación periódica de GPU | 6.998,143 ms | 6.998,829 ms | +0,686 ms |
| Tráfico y variación de tiempo | 6.201,739 ms | 6.209,971 ms | +8,232 ms |
| Total en tres minutos | 14.086,022 ms | 14.092,780 ms | **+6,758 ms** |

La mediana de la diferencia fue cero. Mejoraron 85 casos, empataron 170 y empeoraron 95. Los extremos fueron −1,986 s y +2,178 s. La densidad media solicitada pasó del 53,87 al 54,57 % **de la base** del perfil y los cambios por ruta bajaron de 7,85 a 6,03. Al cambiar la densidad cambia el instante en que cae el siguiente fotograma y pueden variar las muestras dentro de cada periodo de carga. El peor caso combinó 15 segundos de tráfico denso, respuesta de cuatro segundos y variación de hasta 2 ms.

Los 6,758 ms son el cambio medio acumulado por ruta. La comparación histórica redondea hacia abajo cada suma a milisegundos antes de calcular la media. El modelo no ejecuta el limitador real ni mide la CPU, la GPU o la memoria de una portátil. [Resultados originales](https://github.com/venezuela412/VODKA-Boreal/blob/v1.0.0-pre.10/docs/population-pre9.csv) · [Desglose de los 350 casos](https://github.com/venezuela412/VODKA-Boreal/blob/v1.0.0-pre.10/docs/intervals-60-pre9.csv)

Para repetirlo, ejecuta `./scripts/compare-population.ps1` desde las fuentes con la etiqueta de pre.8 disponible. Filtra `cap=60` en los dos archivos `*-mixed.csv` y resta `before` de `after`. El controlador Auto de pre.10 reprodujo las columnas originales de pre.9 en las 1.050 rutas. Las opciones de mayor población se prueban por separado en `scripts/test-frame-pacing.rs`.

## Coste de preparar dibujos

La caché de copias se vaciaba recorriendo las 64 posiciones aunque hubiese una sola ocupada. Ahora registra las posiciones ocupadas en una máscara de 64 bits. Se conservan las comprobaciones de dirección y longitud y el orden de liberación. Para dibujos sin lista de rectángulos se evita una consulta adicional de pipeline.

| Entradas ocupadas | Caché anterior | Caché de pre.10 |
|---:|---:|---:|
| 1 | 0,700 ms | 0,143 ms |
| 2 | 0,752 ms | 0,253 ms |
| 4 | 0,997 ms | 0,501 ms |
| 8 | 1,683 ms | 0,952 ms |
| 16 | 2,897 ms | 1,855 ms |
| 32 | 5,489 ms | 6,010 ms |
| 64 | 10,544 ms | 7,656 ms |

En esta ejecución de Windows mejoraron seis tamaños y empeoró el de 32 entradas (+9,5 %). En cinco repeticiones locales en Linux x64, las 32 entradas mejoraron en las cinco, con medianas de 7,695 y 5,126 ms, respectivamente. El resultado depende del entorno y de la carga.

Medianas de 11 muestras por tamaño en [Windows x64](https://github.com/venezuela412/VODKA-Boreal/actions/runs/52009573027). Cada muestra incluye 16.384 ciclos de inserción, consulta e invalidación. El tiempo es el total de la muestra. La prueba aísla la caché en CPU, sin Direct3D, y deja fuera la otra optimización de pipeline. La repercusión por fotograma depende del número real de operaciones.

```powershell
rustc --edition 2024 -O scripts/bench-draw-cache.rs -o "$env:TEMP/boreal-draw.exe"
& "$env:TEMP/boreal-draw.exe"
```

## Pruebas y hardware

- En Windows pasaron 34 pruebas de lógica del núcleo y 443 del launcher. De dos pruebas omitidas por defecto se ejecutó además la de unión NTFS.
- Pasaron 355 pruebas de la interfaz. En Chromium se comprobaron los perfiles, el cambio de idioma, la grabación y los controles en 12 tamaños de ventana con la conexión al sistema simulada.
- La prueba de PowerShell compara los cuatro modos de población en 45, 50 y 60 FPS con TAA y con FSR. Verifica los factores de población, el límite de compilación y los ajustes de imagen.
- [vodka-strix](https://github.com/rvsvxx/vodka-strix) publica 30,6 y 34,5 FPS base a 1080p Series X en una Flow Z13 con Ryzen AI Max+ 395 y Radeon 8060S. Su método conserva intervalos de 22 a 100 ms tras 30 segundos. Excluye ritmos superiores a unos 45,5 FPS y pausas largas. Estas cifras no permiten predecir el rendimiento de Boreal ni fijar un máximo para la 8060S.

Para evaluar el cambio, [compara la misma ruta](AMD-PORTATIL.md#comparar-la-densidad-de-población) con AFMF apagado. Si el P99 y las pausas de más de 50 ms apenas cambian al pasar de 1200p a 1080p, revisa las esperas y la ocupación del hilo más activo antes de reducir texturas o distancia. Si cambia mucho la carga de GPU, compara FSR 3.1 y 4 con el mismo modo y la misma resolución.

# Validación de VODKA Boreal 1.0.0-pre.9

## Tráfico y tiempos de fotograma

**Falta medir la estabilidad en el juego.** Las pruebas siguientes ejecutan el [controlador de densidad](crates/larp-hle/src/population/adaptive.rs) con tiempos simulados. No miden la velocidad de una GPU ni predicen los FPS de un dispositivo.

### Qué fallaba

En pre.8, ocho segundos estables bastaban para aumentar la densidad. Si la escena seguía cargada, el aumento podía provocar otra caída. El controlador repetía el ciclo. Además, la primera evaluación de dos segundos tras una reducción podía pedir otra por los intervalos lentos del principio, incluso si el ritmo ya se había recuperado.

Pre.9 espacia los intentos fallidos y exige retrasos recientes para volver a recortar la población en esa primera evaluación. Con el límite de 45 FPS, también detecta retrasos pequeños pero sostenidos. Los demás ajustes gráficos y los perfiles de memoria se mantienen. [Criterios y prueba en el juego](AMD-PORTATIL.md#escenas-con-mucho-tráfico)

### Calle con carga constante

El [simulador](scripts/bench-population.rs) recorre una zona densa durante 120 segundos y otra tranquila durante 90. El modelo asigna 26 ms por fotograma si la población aplicada supera un umbral. Por debajo o justo en ese umbral, asigna el intervalo del limitador. Cada cambio tarda 0, 250 o 1000 ms en tener efecto.

En los 27 casos que superaron el umbral hubo menos cambios de densidad y menos intervalos de 26 ms. Los 15 controles, incluidos los de saturación de GPU y carga de recursos, dieron el mismo resultado. [Ver los 42 casos](https://github.com/venezuela412/VODKA-Boreal/blob/v1.0.0-pre.9/docs/population-steps-pre9.csv)

Ejemplo con un umbral del 80 % del perfil y 250 ms de demora. La última columna mide cuánto tarda el controlador en volver a pedir el 100 % del perfil tras despejarse la calle. La densidad visible depende del juego.

| Límite | Cambios de densidad, pre.8 → pre.9 | Intervalos de 26 ms | Vuelta al 100 % |
|---|---:|---:|---:|
| 45 FPS | 19 → 9 | 780 → 395 | 0,239 → 20,118 s |
| 50 FPS | 21 → 9 | 420 → 190 | 0,660 → 14,680 s |
| 60 FPS | 21 → 9 | 420 → 110 | 0,672 → 12,612 s |

### Recorridos con carga variable

En estos [1050 casos](https://github.com/venezuela412/VODKA-Boreal/blob/v1.0.0-pre.9/docs/population-pre9.csv), la población efectiva se aproxima gradualmente al valor solicitado. Cada recorrido dura unos 180 segundos y combina zonas de tráfico intenso de 5 a 180 segundos, tramos tranquilos, pausas de carga, periodos con la GPU ocupada y variaciones de hasta 2 ms. Los costes y las demoras son supuestos de prueba. Se usaron durante el desarrollo para buscar regresiones.

Se suma el tiempo de todos los intervalos de más de 22 223 µs. Se redondea hacia arriba el intervalo nominal de 45 FPS para que un fotograma exactamente al límite simulado no cuente como retraso. La tabla compara las dos versiones para cada combinación de parámetros y muestra el tiempo medio acumulado por recorrido. Menos es mejor.

| Límite | Mejoran | Iguales | Empeoran | pre.8 | pre.9 |
|---|---:|---:|---:|---:|---:|
| 45 FPS | 196 | 91 | 63 | 45,552 s | 34,392 s |
| 50 FPS | 166 | 64 | 120 | 15,215 s | 14,855 s |
| 60 FPS | 85 | 170 | 95 | 14,086 s | 14,092 s |

A 50 FPS la diferencia media fue pequeña. A 60 FPS hubo más casos que empeoraron que casos que mejoraron y la media subió unos 7 ms en tres minutos. Las diferencias entre escenarios demuestran la sensibilidad del controlador al tipo de carga. El juego puede reaccionar de otra manera.

El peor cambio individual se dio a 45 FPS con tramos de 60 segundos, un coste de tráfico de 12 ms, respuesta de un segundo y hasta 2 ms de variación. El tiempo acumulado en intervalos lentos subió de 45,133 a 63,875 s. La densidad media solicitada pasó del 77,43 % al 81,39 % del perfil. Si tu recorrido empeora de forma repetida, puedes comparar con [pre.8](https://github.com/venezuela412/VODKA-Boreal/releases/tag/v1.0.0-pre.8) en otra carpeta. Conserva los archivos locales, incluidas las partidas y `shader-replace`.

En el CSV, `changes` cuenta cambios de densidad, `over45_ms` mide el tiempo acumulado de la tabla y `late_ms` suma los intervalos que superan en más del 5 % el presupuesto del límite configurado. Divide `density_x100` entre 100 para obtener la densidad media solicitada como porcentaje del perfil, ponderada por tiempo.

### Repetir la comparación

Desde un clon con la etiqueta `v1.0.0-pre.8`, Rust estable y PowerShell, ejecuta los comandos siguientes. El primero guarda los cuatro CSV de las dos versiones en una carpeta temporal e imprime su ruta. El segundo y el tercero prueban la lógica del núcleo.

```powershell
./scripts/compare-population.ps1
rustc --edition 2024 --test scripts/test-frame-pacing.rs -o "$env:TEMP/boreal-pacing.exe"
& "$env:TEMP/boreal-pacing.exe"
```

Para comparar en el juego, usa el [mismo recorrido con ambas versiones](AMD-PORTATIL.md#comparar-pre8-y-pre9). Mantén fijos la resolución, la potencia y el escalador. Una mejora en la media puede ocultar pausas largas.

### Pruebas de integración

- En [Windows x64 con MSVC](https://github.com/venezuela412/VODKA-Boreal/actions/runs/52007002911) se ejecutaron los dos escenarios de simulación, las 29 pruebas de lógica del núcleo y las pruebas del launcher.
- En Wine pasaron 439 pruebas del launcher, con dos casos omitidos. Las ocho del grabador pasaron también por separado.
- La interfaz superó 354 pruebas, la comprobación de tipos y la compilación. En Chromium con las funciones de Windows simuladas se probaron las 21 combinaciones de resolución y límite de FPS, los controles de mando, la actualización, la captura y los textos en español e inglés.

# Validación de VODKA Boreal 1.0.0-pre.8

Esta actualización reduce el trabajo que hace la CPU para reorganizar las texturas cuando hay presión de memoria. El cambio no altera la resolución, la versión de FSR ni los límites de FPS. **Todavía no hay una medición en el juego que confirme más de 45 FPS estables.**

## Prueba de CPU

El [programa de comparación](scripts/bench-streaming.rs) realiza 16 384 búsquedas por pasada. La versión anterior recorría los bloques de memoria con espacio libre para encontrar cada textura. Esta revisión prepara un índice de 256 bytes para listas de 5 a 64 bloques antes de tomar el bloqueo de las texturas. Con cuatro o menos utiliza el recorrido anterior. Una coincidencia siempre exige comprobar el identificador completo.

Los tiempos siguientes son las medianas de once muestras de 64 pasadas cada una. Se incluye el tiempo de construir el índice en cada pasada. La carga es sintética y utiliza direcciones simuladas. El tiempo de una pasada solo mide las consultas, sin la comunicación con Direct3D, la copia de las texturas ni la presentación de un fotograma.

Resultados en [Windows x64 con MSVC](https://github.com/venezuela412/VODKA-Boreal/actions/runs/52005182139). Menos tiempo es mejor.

| Bloques | Recorrido de pre.7 (µs) | Búsqueda de pre.8 (µs) |
| ---: | ---: | ---: |
| 1 | 10,873 | 10,446 |
| 4 | 29,582 | 32,240 |
| 8 | 53,659 | 18,235 |
| 16 | 108,770 | 15,393 |
| 32 | 193,506 | 13,298 |
| 64 | 399,325 | 18,809 |

Con cuatro bloques la prueba tardó 2,658 µs más. Las dos primeras filas utilizan un recorrido lineal en ambas versiones. El beneficio se aprecia en las listas más largas.

El segundo ejercicio del mismo programa contabiliza 256 liberaciones por fotograma durante 32 fotogramas. Las liberaciones se agrupan únicamente cuando coinciden el envío a la GPU y el fotograma. El periodo de espera de tres fotogramas y la confirmación de la GPU se conservan. La mediana para el conjunto de 32 fotogramas simulados pasó de 81,085 a 13,362 µs.

### Repetir las mediciones

Desde el código fuente en Windows, con Rust estable y PowerShell, ejecuta lo siguiente.

```powershell
rustc --edition 2024 -O scripts/bench-streaming.rs -o "$env:TEMP/boreal-streaming.exe"
& "$env:TEMP/boreal-streaming.exe"
rustc --edition 2024 --test scripts/test-frame-pacing.rs -o "$env:TEMP/boreal-pacing.exe"
& "$env:TEMP/boreal-pacing.exe"
```

El programa imprime nanosegundos por pasada. La duración varía con la máquina y la actividad de otros procesos. El rendimiento global depende también de la frecuencia con que el juego necesite compactar memoria. Para comparar FPS y tirones, sigue la [prueba de recorrido](AMD-PORTATIL.md#comparar-pre7-y-pre8).

## Comprobaciones

- Las pruebas de equivalencia cubren búsquedas fallidas, entradas repetidas, colisiones y listas de distintos tamaños. La contabilidad de bytes se comparó con la anterior a lo largo de 800 fotogramas simulados con distintas esperas de GPU.
- Una prueba adicional en el entorno de desarrollo comparó la selección de texturas de pre.7 y pre.8 con 240 distribuciones de memoria simuladas. Coincidieron los 54 383 grupos y su prioridad. El orden dentro de una misma prioridad no se fija. Se incluyeron identificadores compartidos, texturas pendientes y cambios en curso.
- En Wine pasaron 439 pruebas del launcher y se omitieron dos. Los ocho casos de la captura pasaron también por separado. La interfaz superó 354 pruebas, la comprobación de tipos y la compilación. En Chromium, con el entorno de Windows simulado, se probaron las 21 combinaciones de resolución y límite de FPS, la captura, los mandos y la actualización.

- En Windows x64 con MSVC pasaron 23 pruebas del núcleo y 441 del launcher. Dos casos se omitieron en la ejecución general. Uno se ejecuta en un proceso hijo y el de las uniones NTFS pasó por separado.

# Validación de VODKA Boreal 1.0.0-pre.7

**No hay una medición de FPS en el juego para esta versión.** El perfil de 50 FPS fija un intervalo de 20 ms. La gestión de memoria busca evitar picos de trabajo y dejar margen a las cargas. Falta comprobar en una portátil AMD el efecto en los tiempos de fotograma, las texturas y los cierres.

| Prueba | Resultado |
|---|---|
| [Windows x64 con MSVC](https://github.com/venezuela412/VODKA-Boreal/actions/runs/52003898085) | 441 pruebas del launcher aprobadas, cero fallos. Dos casos omitidos en el grupo general. Uno se ejecuta como proceso hijo y el caso de uniones NTFS pasó aparte. También pasaron 18 pruebas de lógica del núcleo y las de PowerShell. |
| Windows x64 en Wine | 439 pruebas del launcher aprobadas y dos omitidas. Las ocho del grabador pasaron también por separado. |
| Interfaz | 354 pruebas, comprobación de tipos y compilación de producción aprobadas. En Chromium con el entorno nativo simulado se comprobaron las 21 combinaciones de tamaño y límite, el modo nativo, el mando, los idiomas, las actualizaciones y la captura. |
| Informe de volumen | Con 108 000 intervalos y 2160 muestras simuladas, el TXT y el resumen del ZIP coincidieron. Se verificaron los porcentajes contra el CSV, un déficit máximo de 150 MiB y diez esperas de paginación introducidas en los datos. |
| Memoria | La prueba adicional de comparación lleva el total local a 19 casos de lógica. Se comprobó el margen de 1 a 16 384 MiB y la limpieza con siete presupuestos distintos. |

## Qué cambia en 8 GiB

Boreal calcula el objetivo a partir del presupuesto local de Windows, limitado por la opción manual de presupuesto si se especificó. Hasta 8 GiB se reserva como mínimo la mayor cantidad entre 160 MiB y 1/16 del presupuesto. Entre 8 y 10 GiB el margen adicional se reduce de forma continua. En presupuestos de 10 GiB o más se conserva el cálculo de pre.6.

Mientras el uso está por debajo del objetivo, el núcleo limita el espacio adicional solicitado a la caché de texturas en cada fotograma. Pide hasta 16 MiB si quedan más de 128 MiB hasta el objetivo, o 32 MiB si queda menos margen. Las texturas se liberan enteras. La cantidad real puede variar y el límite de tamaño de la caché sigue teniendo prioridad. Al alcanzar el objetivo deja de aplicarse el tope de 16 o 32 MiB. Los bloques completamente vacíos pueden liberarse tras cuatro segundos cerca del objetivo o dos segundos cuando quedan 256 MiB o menos de presupuesto. Se conserva la respuesta de emergencia si se supera el presupuesto o hay una espera de paginación con presión.

### Comparación reproducible

Ejemplo calculado con 32 MiB libres en los bloques de texturas y un uso 20 MiB por debajo del objetivo nuevo. Ambos cálculos reciben exactamente el mismo uso en cada fila. La última columna indica cuánto espacio adicional se pide a la caché en la primera pasada. No representa memoria liberada en una partida.

| Presupuesto | Objetivo pre.6 | Objetivo pre.7 | Petición pre.6 → pre.7 |
|---|---|---|---|
| 6144 MiB | 5952 MiB | 5760 MiB | 140 → 32 MiB |
| 7168 MiB | 6944 MiB | 6720 MiB | 172 → 32 MiB |
| 8192 MiB | 7936 MiB | 7680 MiB | 204 → 32 MiB |
| 10 240 MiB | 9920 MiB | 9920 MiB | 588 → 588 MiB |

Desde la raíz del código fuente, con Rust estable en Windows, ejecuta las mismas funciones sin abrir el juego.

```powershell
rustc --edition 2024 --test scripts/test-frame-pacing.rs -o "$env:TEMP/boreal-pacing.exe"
& "$env:TEMP/boreal-pacing.exe"
```

## Referencias consultadas el 26 de diciembre de 2026

- [VODKA-IS-BETTER-TRIM 0.9.2-trim.1](https://github.com/shepy-dev/VODKA-IS-BETTER-TRIM/releases/tag/v0.9.2-trim.1) describe la liberación temprana de bloques vacíos en tarjetas de hasta 10 GiB. Aquí se conserva el umbral anterior de compactación para evitar trabajo extra de copia durante el recorrido.
- [Redline 0.5.0](https://github.com/xSavunBeyHD/redline/releases/tag/v0.5.0) documenta un margen preventivo para la RX 6600. Publica entre 24,7 y 30,1 FPS del juego y entre 48 y 58 con generación. Boreal mantiene desactivada la generación y no fuerza la descarga de la caché del controlador.
- [Vodka_AMD 0.9.0-amd.3](https://github.com/Momenzi/Vodka_AMD/releases/tag/v0.9.0-amd.3) usa bloques más pequeños en tarjetas de 8 GB. El [informe del proyecto](https://github.com/Momenzi/Vodka_AMD) cita 36 FPS diurnos en la RX 6600 XT con amd.2, a 1080p con FSR Calidad. Esa medición no se puede extrapolar a una APU.

Para probar en una portátil, compara los dos recorridos con idéntica resolución, perfil de energía y caché preparada. Cambia solo `LARP_BOREAL_VRAM=0` entre las dos series. Revisa P99 y pausas por minuto, además del margen mínimo y los incrementos de paginación. [Guía de lectura del informe](AMD-PORTATIL.md#memoria-gráfica-y-50-fps)

# Validación de VODKA Boreal 1.0.0-pre.6

**Pendiente de medir en una portátil AMD con el juego.** Los límites de 45 y 60 FPS y los tamaños de salida son ajustes solicitados. Para saber si una GPU puede mantenerlos faltan tiempos de fotograma en el mundo abierto. Tampoco se ha podido confirmar la desaparición de los destellos blancos ni descartar cierres.

| Prueba | Resultado |
|---|---|
| [Windows x64 con MSVC](https://github.com/venezuela412/VODKA-Boreal/actions/runs/52001719919) | 439 pruebas del launcher aprobadas, cero fallos. Dos casos se ejecutan fuera del grupo principal. Uno se lanza como proceso hijo y el de uniones NTFS pasó en una ejecución aparte. |
| Núcleo y scripts | 14 pruebas de lógica sin GPU aprobadas. Cubren tiempos, control de población, descriptores, memoria y espera activa. Los perfiles y el análisis de registros pasaron en PowerShell. |
| Ejecutable de pruebas en Wine | 437 pruebas aprobadas, dos omitidas. Las seis pruebas de captura se repitieron aparte. |
| Interfaz | 354 pruebas aprobadas, comprobación de tipos y compilación de producción. En Chromium con el entorno de Windows simulado se probaron las siete salidas, ambos límites, cambios y cancelación, idioma, perfiles, mando e informes. |
| Panel compacto | Con 820 píxeles de ancho se comprobó que los botones caben sin desplazar el panel de imagen en alturas entre 520 y 800, incluidos los cambios de distribución. |
| Registro | Muestras simuladas de 16:10 con cambio a 16:9. Se verifica el aviso de resolución, el último tamaño válido de escalado y que se excluyen las rutas del equipo. |

## Criterios de la actualización del 26 de diciembre de 2026

- [AMD FSR SDK 2.4.0](https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/releases/tag/v2.4.0) incluye FSR 4.1.2 para determinados Ryzen, entre ellos Ryzen AI Max 300 y 400. Boreal ya usaba este SDK. Se conserva FSR 3.1 para el Z1 Extreme. F10 permite comprobar el proveedor activo.
- La última referencia original que se pudo contrastar fue VODKA 0.9.0-rc.4, revisión `2c103816123d`. Las notas de los cambios 1272 y 3853 describen el filtro de reserva y el ajuste secundario de nivel de detalle. En Boreal el relleno de descriptores nulos sobrescribía el filtro lineal de las posiciones de reserva. Ahora conserva ese rango. Los perfiles portátiles omiten el ajuste secundario. Para comparar con el anterior, usa `LARP_SECONDARY_BIAS=1`.
- [Vodka_AMD 0.9.0-amd.3](https://github.com/Momenzi/Vodka_AMD/releases/tag/v0.9.0-amd.3) documenta bloques más pequeños y esperas breves del traductor. En Boreal, si el presupuesto de DXGI es de hasta 8 GiB, al crear el asignador se limita el bloque base a 16, 32 o 64 MiB según queden menos de 2, entre 2 y 4 o al menos 4 GiB de margen. Se respeta `LARP_TEX_BLOCK_MB`. El tamaño del bloque se mantiene durante la sesión.
- La espera activa se prueba una sola vez por lote cuando queda una única lista que otro hilo ya está procesando. Empieza en 8 µs, con un máximo predeterminado de 12 µs a 45 FPS y 24 µs a 60 FPS. Si falla varias veces seguidas, se omiten 32 intentos. Para medir el efecto, repite el recorrido con `LARP_THIN_SPIN_US=0`. La espera puede aumentar el consumo de CPU.
- [Redline 0.5.0](https://github.com/xSavunBeyHD/redline/releases/tag/v0.5.0) y [vodka-rdna2 0.9.2-rdna2.3](https://github.com/HIIkatsu/vodka-rdna2/releases/tag/v0.9.2-rdna2.3) describen pruebas en la RX 6600. Una APU comparte memoria con la CPU. No se activaron purgas de caché del controlador ni excepciones específicas de esa tarjeta.
- GitHub [bloqueó los repositorios originales](https://github.com/github/dmca/blob/master/2026/12/2026-12-22-take-two.md). Esta revisión mantiene el formato del paquete de 182 shaders de sustitución. Si ya está verificado, se reutiliza. No se han incorporado paquetes de otras ramas.

## Comparar en la misma zona

Con la caché preparada, fija la potencia y el límite de FPS. Usa **Grabar y jugar** y recorre el mismo cruce tres veces por ajuste. Compara 1200p y 1600p en 16:10 o 1080p y 1440p en 16:9. Mantén fijas las texturas y la distancia. Repite con FSR Calidad y FSR Native AA. Descarta tomas con aviso de resolución. Compara P99, pausas de más de 50 ms por minuto y esperas coincidentes. Anota el minuto de cada destello. [Cómo leer la captura](AMD-PORTATIL.md#grabar-un-informe)

# Validación de VODKA Boreal 1.0.0-pre.5

**Pendiente en hardware AMD** · Falta medir el coste de grabar una partida y reproducir los tirones y destellos del mundo abierto. La captura permite buscar coincidencias entre acontecimientos. Una espera simultánea por sí sola no demuestra la causa de una caída.

| Comprobación | Resultado |
|---|---|
| [Windows x64 con MSVC](https://github.com/venezuela412/VODKA-Boreal/actions/runs/50916383747) | 437 pruebas del launcher aprobadas y cero fallos. Dos casos omitidos en la ejecución normal. La unión de carpetas en NTFS pasó por separado. El otro es un auxiliar que usa la prueba de búsqueda de DLL. Pasaron también los 10 casos de dibujo y ajuste de población. |
| Windows x64 en Wine | 435 aprobadas, dos omitidas y cero fallos. Los cinco casos del grabador se repitieron aparte. |
| Interfaz | 352 pruebas aprobadas, comprobación de tipos y compilación de producción. En Chromium con el entorno de Windows simulado se probó cancelar el selector, recordar y cambiar la carpeta, abrirla, copiar el resumen, detener la partida y lanzar otra sin grabar. |
| Salida del juego | Las pruebas simulan salida normal, parada, fallo de inicio y cierre con código `0xC0000005`. Comprueban informes independientes, rutas no válidas, ausencia de registros sin filtrar y recuperación si el ZIP ya existe. |
| Captura simulada | El emisor del núcleo con contadores simulados produjo 120 intervalos y cuatro muestras de sistema. El grabador de Windows identificó una pausa de 74 ms con esperas simultáneas de GPU, pipelines y texturas. Se comprobaron los tres CSV, el resumen del ZIP y el TXT externo. Con la grabación apagada, el emisor no produjo ninguna fila. |
| Interrupción del proceso | En Wine se terminó a la fuerza un programa de prueba que emitía fotogramas. El grabador pudo cerrar el ZIP. Al interrumpir también el grabador quedaron filas en los CSV temporales. |
| Volumen | Se verificó el contenido de un ZIP de 108 000 intervalos y 1 800 muestras simuladas. El tamaño depende de los valores registrados. |
| Arranque | Con y sin una GPU simulada, el grabador entregó tiempos y muestras de sistema. Sin dispositivo dejó en blanco los campos de memoria gráfica. El muestreo solo consulta un dispositivo ya creado por el juego. |

Para repetir la prueba en una portátil, usa **Grabar y jugar**. Recorre una zona tranquila y otra con tráfico. Repite el trayecto con la misma potencia y los mismos ajustes. Revisa [los archivos del informe](AMD-PORTATIL.md#grabar-un-informe) y compara los intervalos largos con el momento del tirón.

# Validación de VODKA Boreal 1.0.0-pre.4

**Pendiente en hardware AMD** · Falta medir los FPS y los tirones en una partida real. Las pruebas siguientes no permiten garantizar 60 FPS ni descartar destellos, microcortes o cierres del juego.

## Qué pasó con los 20 fallos

Los 20 casos de pre.3 pertenecían al launcher. Había errores reales en la migración de ajustes, el inicio de procesos y la preparación de shaders. Otras pruebas aún esperaban modos retirados, opciones antiguas o la activación predeterminada de complementos de NVIDIA. Se corrigieron esas expectativas y se probaron por separado la selección explícita de esos complementos y el inicio de un perfil AMD sin generación de fotogramas.

Dieciséis pruebas conservan el nombre. Tres cambiaron de nombre al sustituir el modo retirado `balanced` por la preparación actual. La cuarta comprueba los argumentos que acepta el núcleo y que el launcher solo reintenta ante un comando desconocido.

Se amplió la prueba al launcher completo. También se corrigieron el enlace de XInput en MSVC y la comparación de accesos directos cuando Windows expande una ruta abreviada. Los resultados históricos de versiones anteriores figuran más abajo.

| Prueba | Resultado |
|---|---|
| [Windows x64 con MSVC](https://github.com/venezuela412/VODKA-Boreal/actions/runs/50898428277) | 432 pruebas aprobadas y cero fallos. La ejecución normal omite dos casos. Uno es el proceso auxiliar que arranca la propia prueba de búsqueda de DLL. El otro [pasó por separado en NTFS](https://github.com/venezuela412/VODKA-Boreal/actions/runs/50899265631) al comprobar carpetas de partidas duplicadas por una unión de directorios. |
| Windows x64 en Wine | 52 de 52 casos específicos y 190 de 190 en la selección ampliada, antes 169 de 189. La prueba adicional comprueba que un perfil sin generación de fotogramas no cargue un complemento de generación de NVIDIA guardado previamente |
| Interfaz | 351 de 351 pruebas, comprobación de tipos y compilación de producción |
| Perfiles en Chromium | Con una Radeon 8060S simulada, Recomendado y después 1080p a 60 seleccionaron FSR 4 Calidad. Al elegir TAA 1:1 y pasar a 1200p se mantuvieron TAA y el límite de 60 |
| Población y dibujo | 10 de 10 en `scripts/test-frame-pacing.rs`. Incluye equivalencia del orden de las entradas de vértices para 262 144 máscaras. Otras tres pruebas verifican límites, ajustes guardados y grupos de población no disponibles |
| Recorridos simulados | 11 tandas nativas y seis de FSR, de las que cuatro se excluyeron por errores o proveedores no válidos. Dos repeticiones con población fija y dos con adaptación, todas con límite de 60 FPS y dos trabajadores de compilación |
| Registros | Las esperas simultáneas cuentan por separado. Se comprobaron los avisos de controles de población no disponibles y los registros sin datos de rendimiento |

En Wine, la batería completa pasó 430 casos y omitió dos con la configuración regional japonesa para conservar los caracteres de las rutas de prueba. Con otra página de códigos, Wine sustituyó esos caracteres por signos de interrogación. Esta comprobación fue anterior a la corrección de rutas abreviadas, que sí se probó en Windows nativo.

Los grupos de pruebas se solapan. Las capturas de la interfaz y del panel F10 utilizan datos simulados.

La prueba de dibujo comprueba el orden y los índices de los búferes. En una comparación de CPU aislada, recorrer solo las entradas activas fue más rápido con una, tres o seis entradas. Con muchas entradas, el resultado dependió del trabajo simulado por entrada. Falta medir la distribución real de esas llamadas en el juego.

## Tiempo hasta el primer ajuste de población

Se ejecutó el código de pre.3 y pre.4 con las mismas secuencias de seis segundos a un objetivo de 60 FPS. En la primera reducción, el multiplicador pasa del 100 % al 80 % del valor inicial. Los tiempos se cuentan desde el primer intervalo válido, sin pantallas de carga.

| Intervalo simulado | pre.3 | pre.4 |
|---|---|---|
| 25 ms constantes | 2 s | 0,5 s |
| 18 ms constantes | Sin cambio | 1,008 s |
| 16,667 ms constantes | Sin cambio | Sin cambio |
| 25 ms con GPU saturada | 2 s | 2 s |
| 25 ms con espera de compilación o texturas en cada fotograma | 2 s | Sin cambio |

La tabla mide la reacción del ajuste. La aparición de nuevos vehículos y peatones depende del juego. Aún se desconoce cuánto cambia el tiempo de cada fotograma. Para medirlo, [repite la misma ruta con población fija y adaptativa](AMD-PORTATIL.md#comparar-la-densidad-de-población). Para reproducir las comprobaciones sin juego, consulta [Compilación y pruebas](COMPILAR.md#comprobar-los-cambios).

---

# Validación de VODKA Boreal 1.0.0-pre.3

**Faltan pruebas con el juego en hardware AMD.** No se ha medido la estabilidad de 45 o 60 FPS en el mundo abierto. Tampoco se han podido reproducir los destellos blancos, los fallos de texturas o la desconexión de un mando físico. La solicitud experimental de FSR 4 no garantiza que el controlador ofrezca ese proveedor.

| Prueba | Resultado |
|---|---|
| Interfaz | 351 de 351 pruebas, comprobación de tipos y compilación de producción. Incluye la selección de FSR para Z1 Extreme, Z2 Extreme y Ryzen AI Max |
| Paneles y controles | 48 de 48 en `larp-overlay`. Tres pruebas aisladas de combinaciones de mando y selección de proveedores de FSR |
| Creación del contexto FSR | Nueve escenarios con la API de AMD simulada y la función de creación del núcleo. Se comprobó el intento único con 3.1 después de un rechazo limpio de 4, el caso sin versiones enumeradas y la ausencia de reintento tras un error con identificador devuelto |
| Chromium con respuestas de Windows simuladas | Carpeta, selección de FSR 4 Ultra calidad en la 8060S, cambio manual a 3.1, texturas, F9, F10, Mods, cambio de idioma y actualización. Con consultas de XInput de 85 ms y un corte de 750 ms el indicador se mantuvo conectado. Tras 2,5 s de ausencia ya indicaba desconexión |
| PowerShell | Comparación de seis recorridos simulados. Aceptó proveedores confirmados 4.1.2 y 3.1.10. Excluyó proveedor de reserva, versión sin confirmar, cambios de proveedor y fallo de FSR |
| Launcher de Windows x64 en Wine | 52 de 52 casos específicos, entre ellos las seis combinaciones de salida y límite, el inicio con FSR sin generación y el actualizador |
| Selección ampliada en Wine | 169 de 189. Coinciden los 20 fallos de pre.2 que se enumeran al final. Incluyen diferencias de migración, preparación, entorno del proceso y funciones NVIDIA |

Los grupos de pruebas se solapan. Los valores del hardware y de las rutas simuladas sirven para comprobar la lógica. Las capturas del README y la [vista del panel F10](https://raw.githubusercontent.com/venezuela412/VODKA-Boreal/v1.0.0-pre.3/docs/boreal-f10.png) usan datos de ejemplo. Ninguna de estas pruebas permite concluir que el juego mantenga una tasa determinada o que esté libre de fallos.

Se comprobó el SHA-256 del archivo `amd_fidelityfx_upscaler_dx12.dll` de [AMD FSR SDK 2.4.0](https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/releases/tag/v2.4.0) frente al valor del catálogo del launcher. El proveedor consultado con `ffxQuery` identifica la versión de la interfaz creada. El SDK decide qué modelo utiliza internamente.

## Comprobar en el dispositivo

- Repite la misma escena con la caché preparada, potencia y temperatura comparables, y la interpolación del controlador desactivada. Revisa P99, pausas por minuto, FPS y detalle fino al mover la cámara.
- Compara FSR 3.1 y FSR 4 solo si cambia el proveedor activo. Para investigar destellos, usa TAA 1:1 con la misma salida, sin mods y sin cambiar las texturas.
- Verifica la reconexión del mando integrado y las combinaciones View + R3 y View + Menu dentro del juego.
- [Procedimiento y criterios para el recorrido](AMD-PORTATIL.md#cómo-saber-si-mantiene-el-ritmo)

---

# Validación de VODKA Boreal 1.0.0-pre.2

**Sigue pendiente una prueba con el juego en una portátil AMD.** No se ha reproducido aquí la pantalla negra en 52 010 de 102 452 pipelines, ni se ha medido la estabilidad a 40–65 W. Los límites de 45 y 60 FPS indican la configuración solicitada.

| Prueba | Resultado |
|---|---|
| Interfaz web | 348 de 348, comprobación de tipos y compilación de producción |
| Chromium con respuestas nativas simuladas | Selección y confirmación de carpeta, ajuste automático a 1200p, petición de inicio, cambio de idioma, entrada y salida de ajustes, una única petición de actualización al arrancar |
| Tacto y mando simulados | Cambio de resolución y límite, cruceta, cancelación y panel de actualizaciones a 1040 × 700 y 820 × 560 |
| Densidad ambiental | 7 de 7 en el módulo aislado con la plataforma simulada. Se comprobaron los límites, grupos incompatibles, sobrecarga sostenida, recuperación, pausa e intervalos irregulares |
| PowerShell | Pruebas de perfiles, caché de componentes, conservación de datos y rutas con espacios. Recorridos simulados con perfiles fijos y adaptativos, cierres, capturas incompletas y cambios de resolución |
| Windows x64 en Wine | 50 de 50 casos específicos de perfiles, preparación, validación de caché, arranque y actualizador |
| Selección ampliada de Windows en Wine | 167 de 187. Los mismos 20 casos fallaron en pre.1. Se enumeran en el informe histórico de abajo. Algunas pruebas esperan modos de preparación antiguos u opciones de NVIDIA |

## Interpretación de los resultados

- La versión anterior podía pedir una preparación completa y volver a procesar la lista de creación al iniciar el juego. La nueva ruta usa preparación rápida y compilación selectiva. Con caché válida conserva el trabajo reutilizable. Al cambiar el núcleo o el controlador puede reconstruirse el índice de pipelines. Las primeras visitas a una zona aún pueden producir pausas.
- El control de densidad solo actúa al detectar que el juego dibuja el mundo y admite los ajustes de población. Se comprobó con intervalos simulados de 35 ms y una secuencia posterior estable. Una prueba de recuperación con el equipo de compilación ocupado no recuperó densidad. Se midieron 71 de 788 intervalos por encima de 24,44 ms. Superaba el 5 % de retrasos permitido para recuperar detalle. Al repetir con menos carga, 15 de 1 014 intervalos llegaron tarde y la densidad volvió a subir. Una prueba con reloj simulado confirmó que se recupera un nivel por cada cuatro ventanas estables de dos segundos.
- Los controles táctiles y del mando se probaron en la interfaz web. Faltan la pantalla táctil física, XInput en una portátil AMD y la presentación en la pantalla integrada. El selector de carpetas usa Windows.
- El actualizador requiere una versión superior marcada como Latest y sus archivos. La comprobación de interfaz simula la respuesta de una versión futura. El reinicio automático después de una actualización pública entre dos versiones reales de Boreal está pendiente.

Para medir en el equipo, compara dos pasadas de la misma escena con igual potencia, caché ya preparada y el mismo límite de FPS. Revisa `P99Ms`, `LatePct` y `HitchesPerMin`. La [guía para portátiles AMD](AMD-PORTATIL.md#tirones-en-el-mundo-abierto) explica el modo de comparación.

---

# Validación de VODKA Boreal 1.0.0-pre.1

**Compilación experimental para Windows x64.** El launcher puede pedir 1920 × 1080 y 1920 × 1200 a escala 1/1 con un límite de 45 o 60 FPS. Las pruebas verifican la configuración, los archivos y el comportamiento del lanzador. No se ejecutó el juego ni se midieron los FPS en una portátil AMD. Faltan la validación del búfer de imagen, el tiempo de fotograma, las temperaturas y la estabilidad bajo carga.

## Qué cambió

- La Radeon 8060S inicia en 1080p a 45 FPS cuando no hay un perfil guardado. Los seis perfiles portátiles solicitan Series X por defecto. Para actualizar una instalación anterior, elige explícitamente la tarjeta **1080p · 45 FPS** o **1200p · 45 FPS** con **TAA 1:1**.
- El control de escala interno del juego permite pedir una relación 1/1 con Series X. Se evita la limitación de escala de Series S y el redondeo de FSR a múltiplos de 16. El juego admite 1080p directamente. 1200p requiere que funcione el soporte 16:10 integrado. Si falla, la salida puede bajar a 1080p.
- Se revisaron las opciones que reciben la preparación de shaders y el juego. La comprobación de caché ahora distingue una carpeta vacía, un índice incompleto y una muestra de datos dañada. Se añadió el código de reinicio de GPU `0x887A0007` a los que solicitan un arranque de recuperación.
- En algunos monitores ultrapanorámicos el modo automático enviaba una resolución distinta de la vista previa y del presupuesto de memoria de la interfaz. Ahora las dos selecciones coinciden y se conservan los tamaños explícitos.
- El analizador lee la consola que notificó el núcleo. Identifica arranques de Series S, registros sin identificación, pruebas interrumpidas o sin tiempos, avisos de cambio de resolución y ajustes nativos sin confirmar. Las conserva en el CSV y las omite en las medias. `NativeSettingsRead` refleja el registro del juego y no garantiza que la GPU haya renderizado exactamente ese tamaño.

## Comprobaciones

| Prueba | Resultado | Alcance |
|---|---|---|
| Interfaz web | 344 de 344 | TypeScript, compilación web, tarjetas, estado bloqueado y selección previa. |
| Módulo del juego en Linux | 64 de 64 | Incluye los tamaños admitidos y 16:10. Se corrigió la disponibilidad de la dependencia de registro en Linux. |
| Caché de shaders en Linux | 9 de 9 y 1 adicional | Comprobación de índices truncados y datos dañados. La prueba opcional usó una carpeta de 93 archivos DXIL distintos para verificar importación y lectura. |
| Comprobaciones aisladas en Linux | 38 de 38 | Código de perfiles, ajustes, presupuesto, temporización y preparación con adaptadores de plataforma simulados. |
| Casos específicos de Windows en Wine | 37 de 37 | Perfiles, carga y guardado, comandos de las dos fases, resolución, reinicio de GPU y validación de shaders. Incluye una prueba del enlace para comunicar fallos. |
| Selección ampliada de Windows en Wine | 167 de 187 | Los 20 fallos aparecen también al probar la base original. Se detallan al final. |
| Base original en Wine | 152 de 179 | Misma selección por módulos. Se corrigió la selección automática de resolución. También se adaptaron pruebas para los datos AMD de la interfaz y la migración del antiguo modo de preparación. Los totales no miden mejoras de FPS ni cierres evitados. |
| PowerShell | Correcto | Proceso simulado con rutas con espacios, cuatro combinaciones nativas, dos perfiles anteriores, copia de seguridad, duplicados, comentarios, archivos dañados, restauración del entorno y reparación de un shader alterado. |
| Recorridos | Correcto | Capturas sintéticas con grabación y reproducción. Se comprobaron cierres con y sin tiempos, salida con fallo después de la marca final, registro de fallo, cambio a 1080p, falta de confirmación, consola incorrecta y dos perfiles de 720p. |
| [Instalador en Windows x64](https://github.com/venezuela412/VODKA-Boreal/actions/runs/50845443033) | Correcto | Instalación silenciosa, comprobación de los 29 archivos frente al ZIP, accesos directos, protección de otra instalación, reinstalación y desinstalación conservando un archivo de usuario. Esta prueba no abre el juego. |
| ZIP extraído | Correcto | Integridad SHA-256, arquitectura y dependencias, símbolos de Direct3D, importación diferida del cargador WebView2, identificadores coincidentes, comprobación incluida de PowerShell y arranque de diagnóstico en Wine. |

Las pruebas se solapan. No se suman entre sí. Para revisar el analizador sin ejecutar el juego, usa `.\scripts\test-handheld.ps1` dentro del paquete. La guía `AMD-PORTATIL.md` describe las capturas reales a 40–65 W. Para comparar el mismo perfil recoge un recorrido tras el calentamiento, P99, pausas de más de 50 ms y la temperatura sostenida. Si hay un cierre, guarda los registros.

## Procedencia y límites

- Etiqueta `v1.0.0-pre.1` sobre [vodka-rdna d1d41b3](https://github.com/VGLALALA/vodka-rdna/tree/d1d41b3c473be35acbacfb80e9831b65f4d375f6). El ZIP de fuentes incluye la receta de compilación cruzada `build-llvm.sh`.
- Interfaz de Windows compilada desde `3e89800`. Se reutilizó el núcleo x86-64-v3 de `3ad371f` enlazado con el ajuste de símbolos COM de `810f3ed`. Ambos ejecutables comparten el mismo identificador de compilación. El nuevo lector de caché solo se llama desde el launcher. La entrega carece de firma digital, del juego y de un ejecutable específico de Zen 5.
- Linux con LLVM MinGW y Wine 10. El entorno no dispone de GPU Radeon, del juego ni del entorno completo de ejecución de WebView2. En la ayuda de `vodka.exe run --help` se verificó que el núcleo admite `--console series-x`. También se comprobó la respuesta esperada del launcher a una carpeta sin ajustes. La ventana gráfica, el controlador real, el mando y las sesiones largas quedan pendientes de comprobar en el equipo.

## Fallos reproducidos en ambas versiones

Hay diferencias entre el proyecto y las pruebas sobre migración de configuraciones, preparación de shaders, variables de entorno y funciones NVIDIA. Son fallos de pruebas automatizadas. Se desconoce su impacto en una partida real en un dispositivo AMD. Algunas pruebas esperan opciones de una rama anterior, como la preparación `balanced`, mientras este núcleo ofrece `full` y `fast`. No se desactivaron los controles de integridad para hacer pasar esas pruebas.

En particular, `default_play_command` espera un nombre de ejecutable fijo, aunque el manifiesto de prueba especifica `title.exe`. El ejecutable real se determina leyendo `MicrosoftGame.config`. Otros casos esperan valores de DLSS o del generador de fotogramas de NVIDIA, que los perfiles portátiles de AMD desactivan. Queda por comprobar en Windows la migración de configuraciones antiguas, las anulaciones por variables de entorno y las rutas de recuperación de shaders.

### `budget::tests`

- `trim_order_round_trips_through_the_real_settings_writer`

### `config::tests`

- `migrates_launch_or_ini_customizations_independently_and_skips_local_paths`

### `process::tests_contract`

- `configured_play_and_balanced_have_distinct_environment_contracts`
- `default_play_command`
- `every_action_removes_stale_managed_values_and_inherits_user_overrides`
- `explicit_profile_and_play_probe_have_different_guards_and_environments`
- `only_an_unsupported_failed_preparation_can_fall_back_and_never_balanced`
- `preparation_can_omit_a_relative_profile_but_play_requires_absolute_data`
- `prepare_and_legacy_translate_argv_and_environment`

### `process::tests_launch`

- `ada_uses_only_one_ngx_hook_when_int8_upscaling_is_selected`
- `an_inherited_xess_rate_keeps_every_dlss_hook_out`
- `balanced_matches_play_manifest_inputs_without_play_side_effects`
- `balanced_respects_xess_and_tolerates_missing_play_only_files`
- `mfg_unlocker_auto_resolves_and_requires_streamline`
- `play_and_preparation_keep_dlss_frame_generation_ready_while_it_is_off`
- `playtest_migrates_legacy_launch_settings_like_gui_without_saving`
- `shader_preparation_forwards_the_profile_without_creating_it`
- `unmanaged_larp_overrides_pass_through`
- `unreadable_mfg_settings_are_left_alone`

### `process::tests_preparation`

- `shader_preparation_uses_legacy_flags_where_supported`
