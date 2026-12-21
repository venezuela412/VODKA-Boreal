# VODKA Boreal 1.0.0-pre.1

Primera versión experimental para Windows x64, orientada a la ONEXFLY Apex con Ryzen AI Max+ 395 y Radeon 8060S.

**Descarga** `VODKA-Boreal-Win64.zip` y extrae la carpeta completa. Abre `vodka-launcher.exe` y selecciona tu copia del juego de Xbox Series. Necesitas WebView2 y acceso a Internet durante la primera instalación. El paquete carece de firma digital y no contiene el juego.

- Los perfiles de 1080p y 1200p arrancan con Series X, escala 1/1 del juego, TAA y generación de fotogramas desactivada.
- Elige 45 FPS para la primera prueba y compara con 60 FPS una vez que termine la preparación de shaders.
- Las pruebas nativas comprueban qué consola registró el núcleo. El informe excluye de las medias las ejecuciones sin confirmar, con fallos o con cambio de resolución.
- Los perfiles portátiles de 720p conservan FSR 3.1 y ahora seleccionan Series X por defecto.

En 1200p, el soporte 16:10 integrado puede volver a 1080p si el ajuste no se aplica. Queda pendiente medir los FPS y la estabilidad sobre una 8060S real.

Consulta la [guía de la Apex](https://github.com/venezuela412/VODKA-Boreal/blob/v1.0.0-pre.1/AMD-PORTATIL.md) y el [informe de pruebas](https://github.com/venezuela412/VODKA-Boreal/blob/v1.0.0-pre.1/VALIDACION.md). El archivo de fuentes corresponde a esta versión y `SHA256SUMS.txt` incluye las sumas de ambos ZIP.
