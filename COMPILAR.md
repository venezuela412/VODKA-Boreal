# Compilar VODKA Boreal

El núcleo y la interfaz tienen que compartir el mismo identificador de compilación. Los dos procedimientos lo generan para cada compilación nueva. El paquete descargable usa la variante x86-64-v3 para Windows x64.

## Windows con MSVC

Desde una copia limpia del repositorio con su historial, instala Rust mediante rustup, el SDK de Windows, Visual Studio Build Tools con C++ para x64, DXC para x64, Node 24, Corepack y WebView2. El archivo `rust-toolchain.toml` fija el compilador de Rust y `launcher/package.json` fija pnpm.

Para un ZIP sin instalador ni variante específica de Zen 5, abre PowerShell desde la raíz y ejecuta lo siguiente.

```powershell
.\scripts\build-release.ps1 -NoZen5 -SkipInstaller
```

La salida está en `dist\VODKA-Boreal-Win64.zip` con las sumas en `dist\SHA256SUMS.txt`. Si DXC está en una ruta distinta de las habituales, establece la variable `DXC` con la ruta del ejecutable. El script comprueba la versión de los tres manifiestos y del historial de cambios.

## Compilación cruzada desde Linux

La versión distribuida se compiló con Rust 1.98.1, LLVM MinGW UCRT 20261215, DXC 1.10 para Linux, Node 24, Corepack y Python 3. Usa una instalación x86-64 con `x86_64-w64-mingw32-clang`, `llvm-strip`, `dxc` y `sha256sum` en la ruta de ejecutables.

```bash
rustup toolchain install 1.98.1 --profile minimal
rustup target add x86_64-pc-windows-gnullvm --toolchain 1.98.1
export RUSTUP_TOOLCHAIN=1.98.1
bash ./build-llvm.sh
```

La receta compila el núcleo y la interfaz, comprueba el cargador de WebView2 del SDK, añade las licencias y genera un ZIP en `dist`. El paquete usa un cargador específico en `webview2/`. El usuario sigue necesitando el entorno de ejecución de WebView2. No se garantiza que los binarios sean idénticos byte a byte entre compilaciones.

## Instalador de Windows

En Windows, instala NSIS 3 y omite `-SkipInstaller` al ejecutar `scripts\build-release.ps1`. El instalador y el ZIP se generan en `dist`.

Para empaquetar el ZIP de la versión preliminar desde Linux necesitas Python 3 y NSIS 3.11 con el destino `amd64-unicode`. Desde la raíz del proyecto, coloca el ZIP original en `dist` y ejecuta lo siguiente.

```bash
python3 scripts/package-setup.py dist/VODKA-Boreal-Win64.zip \
  --version 1.0.0-pre.1 \
  --sha256 6f46070ca44fd0400bc0ded5b626651ce287c8a1d3a8cb4fc8b97fea2cdd21a5
```

El script comprueba la suma del ZIP, genera `VODKA-Boreal-Setup.exe` y escribe su suma en `VODKA-Boreal-Setup.exe.sha256`. El instalador añade accesos directos y un desinstalador para el usuario actual.

## Comprobar los cambios

```bash
cargo test --locked -p larp-game -p larp-pipeline
(cd launcher && corepack pnpm install --frozen-lockfile --ignore-scripts && corepack pnpm test && corepack pnpm build)
```

En PowerShell, ejecuta `.\scripts\test-handheld.ps1`. Desde Windows puedes probar los perfiles y el comando de inicio con Cargo.

```powershell
cargo test --locked --manifest-path launcher/src-tauri/Cargo.toml -- presets::tests process::tests_launch::portable_play
```

Consulta [VALIDACION.md](VALIDACION.md) para conocer el alcance de las pruebas. Las definiciones de automatización heredadas se conservan como referencia en `docs/upstream/workflows/`. El proyecto no replica las publicaciones en servidores de terceros.
