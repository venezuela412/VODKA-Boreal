# Compilar VODKA Boreal

El núcleo y la interfaz tienen que compartir el mismo identificador de compilación. Los dos procedimientos lo generan para cada compilación nueva. El paquete descargable usa la variante x86-64-v3 para Windows x64.

## Windows con MSVC

Usa una terminal de desarrollo x64 con `rc.exe` disponible para incrustar el icono del núcleo. Desde una copia limpia del repositorio con su historial, instala Rust mediante rustup, el SDK de Windows, Visual Studio Build Tools con C++ para x64, DXC para x64, Node 24, Corepack y WebView2. El archivo `rust-toolchain.toml` fija el compilador de Rust y `launcher/package.json` fija pnpm.

Para un ZIP sin instalador ni variante específica de Zen 5, abre PowerShell desde la raíz y ejecuta lo siguiente.

```powershell
.\scripts\build-release.ps1 -NoZen5 -SkipInstaller
```

La salida está en `dist\VODKA-Boreal-Win64.zip` con las sumas en `dist\SHA256SUMS.txt`. Si DXC está en una ruta distinta de las habituales, establece la variable `DXC` con la ruta del ejecutable. El script comprueba la versión de los tres manifiestos y del historial de cambios.

## Compilación cruzada desde Linux

El núcleo usa `x86_64-w64-mingw32-windres` de LLVM MinGW. La variable `WINDRES` permite especificar otra ruta.

La versión distribuida se compiló con Rust 1.98.1, LLVM MinGW UCRT 20261215, DXC 1.10 para Linux, Node 24, Corepack y Python 3. Usa una instalación x86-64 con `x86_64-w64-mingw32-clang`, `llvm-strip`, `dxc` y `sha256sum` en la ruta de ejecutables.

```bash
rustup toolchain install 1.98.1 --profile minimal
rustup target add x86_64-pc-windows-gnullvm --toolchain 1.98.1
export RUSTUP_TOOLCHAIN=1.98.1
bash ./build-llvm.sh
```

La receta compila el núcleo y la interfaz, comprueba el cargador de WebView2 del SDK, añade las licencias y genera un ZIP en `dist`. El paquete usa un cargador específico en `webview2/`. El usuario sigue necesitando el entorno de ejecución de WebView2. No se garantiza que los binarios sean idénticos byte a byte entre compilaciones.

## Publicar una actualización

1. Cambia la versión en `launcher/package.json`, `launcher/src-tauri/Cargo.toml`, `launcher/src-tauri/tauri.conf.json` y `CHANGELOG.md`. Actualiza `Cargo.lock` y compila el núcleo y la interfaz con el mismo identificador.
2. Genera el ZIP portátil y su SHA-256. Conserva el nombre `VODKA-Boreal-Win64.zip` y el directorio interno `VODKA-Boreal/`. Incluye los dos ejecutables. El actualizador valida que el cargador de WebView2 siga siendo el mismo. Un cambio de cargador requiere extraer el ZIP completo en una carpeta nueva.
3. Crea una etiqueta de versión superior, por ejemplo `v1.0.0-pre.12`. Adjunta el ZIP, `SHA256SUMS.txt` y las fuentes correspondientes al borrador en GitHub. Comprueba los archivos y publica como **Latest**. Usa **Preview** en el título si es experimental.
4. Comprueba que `https://api.github.com/repos/venezuela412/VODKA-Boreal/releases/latest` devuelve esa etiqueta y los dos archivos del actualizador. Un commit o una etiqueta sin publicación no activa la actualización.

El usuario de pre.2 o posterior puede pulsar **Actualizaciones → Buscar actualizaciones → Actualizar y reiniciar** o activar **Instalar al abrir**. El programa comprueba la suma SHA-256, guarda una copia de las partidas antes de instalar e intenta reiniciarse desde la misma carpeta. El hash detecta descargas dañadas. Esta compilación carece de firma digital.

## Comprobar los cambios

```bash
cargo test --locked -p larp-game -p larp-pipeline
(cd launcher && corepack pnpm install --frozen-lockfile --ignore-scripts && corepack pnpm test && corepack pnpm build)
```

Para probar los cambios de densidad y el recorrido de entradas de vértices sin compilar el núcleo, ejecuta estas órdenes en Windows desde la raíz de las fuentes.

```powershell
rustc --edition 2024 --test scripts/test-frame-pacing.rs -o "$env:TEMP/boreal-pacing.exe"
& "$env:TEMP/boreal-pacing.exe"
```

En PowerShell, ejecuta `.\scripts\test-handheld.ps1`. Desde Windows, tras compilar la interfaz, ejecuta la batería completa del launcher con Cargo.

```powershell
cargo test --locked --manifest-path launcher/src-tauri/Cargo.toml -- --test-threads=2
```

Consulta [VALIDACION.md](VALIDACION.md) para conocer el alcance de las pruebas. Las definiciones de automatización heredadas se conservan como referencia en `docs/upstream/workflows/`. El proyecto no replica las publicaciones en servidores de terceros.
