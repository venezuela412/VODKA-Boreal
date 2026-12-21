#!/usr/bin/env bash
# Optional cross-build recipe for this source archive. Run at the checkout root
# on Linux x86_64. The project's Windows MSVC build remains scripts/build-release.ps1.
# Prerequisites on PATH: Rust 1.98.1 with the x86_64-pc-windows-gnullvm target,
# LLVM MinGW UCRT 20261215, DXC 1.10 (Linux), Node 24, corepack and Python 3.
set -euo pipefail
export TARGET=x86_64-pc-windows-gnullvm
: "${VODKA_SOURCE_COMMIT:=$(git rev-parse HEAD 2>/dev/null || echo archive)}"
: "${VODKA_BUILD_ID:=${VODKA_SOURCE_COMMIT:0:12}-$(date -u +%Y%m%d%H%M%S)}"
export VODKA_BUILD_ID VODKA_SOURCE_COMMIT
toolchain="$(dirname "$(dirname "$(command -v x86_64-w64-mingw32-clang)")")"
export CC_x86_64_pc_windows_gnullvm=x86_64-w64-mingw32-clang
export CXX_x86_64_pc_windows_gnullvm=x86_64-w64-mingw32-clang++
export AR_x86_64_pc_windows_gnullvm=x86_64-w64-mingw32-ar
export CXXSTDLIB_x86_64_pc_windows_gnullvm=c++
export CFLAGS_x86_64_pc_windows_gnullvm="-fms-extensions"
export CXXFLAGS_x86_64_pc_windows_gnullvm="-fms-extensions"
# Place static runtime archives ahead of MinGW's import libraries.
local_lib="$(mktemp -d)"
for file in libunwind.a libc++.a libc++abi.a; do
    ln -s "$toolchain/x86_64-w64-mingw32/lib/$file" "$local_lib/$file"
done
printf '#!/bin/sh\nexec "%s/bin/x86_64-w64-mingw32-clang" -L"%s" "$@"\n' "$toolchain" "$local_lib" > "$local_lib/link-clang"
chmod +x "$local_lib/link-clang"
export CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER="$local_lib/link-clang"
export CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_RUSTFLAGS="-C target-cpu=x86-64-v3 -C link-arg=-static"
cargo build --locked --release --target "$TARGET" -p larp -j3
(cd launcher && corepack pnpm install --frozen-lockfile --ignore-scripts && corepack pnpm build)
export CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_RUSTFLAGS="-C link-arg=-static -C link-arg=-Wl,--dependent-load-flag=2048"
cargo build --locked --release --manifest-path launcher/src-tauri/Cargo.toml --target "$TARGET" -j3
mkdir -p dist
dest="$(mktemp -d ./dist/VODKA-Boreal-Win64-XXXXXX)"
mkdir -p "$dest"/{scripts,shader-replace,webview2,licenses,docs}
llvm-strip --strip-debug -o "$dest/vodka.exe" "target/$TARGET/release/vodka.exe"
cp "launcher/src-tauri/target/$TARGET/release/larp-launcher.exe" "$dest/vodka-launcher.exe"
cp scripts/{handheld.ps1,get-runtimes.ps1,shader-pack.sha256,test-route-example.txt,test-handheld.ps1} "$dest/scripts/"
cp docs/boreal.svg "$dest/docs/"
cp LICENSE RELEASE.md VALIDACION.md COMPILAR.md AMD-PORTATIL.md README*.md CHANGELOG.md scripts/{play,test-route}.ps1 "$dest/"
cp crates/larp-gpu/d3d12ma/{LICENSE,NOTICES}.txt crates/larp-ultrawide/CREDITS.txt "$dest/licenses/"
cp "$toolchain/LICENSE.TXT" "$dest/licenses/LLVM-LICENSE.txt"
cp llvm-notices/*.txt "$dest/licenses/"
loader=$(find "launcher/src-tauri/target/$TARGET/release/build" -path '*/webview2-com-sys-*/out/x64/WebView2Loader.dll' -print -quit)
echo "86545b66cdb0603bc26b626fb9ad610cb6e71f28d468f5ea66df23b03dda96d5  $loader" | sha256sum --check
cp "$loader" "$dest/webview2/"
python3 - "$dest" <<'PYTHON'
import hashlib, os, sys, zipfile
from pathlib import Path
dest = Path(sys.argv[1])
for name in ['vodka.exe', 'vodka-launcher.exe']:
    if os.environ['VODKA_BUILD_ID'].encode() not in (dest / name).read_bytes():
        raise SystemExit('Inconsistent build identifier in ' + name)
archive = dest.parent / 'VODKA-Boreal-Win64.zip'
with zipfile.ZipFile(archive, 'w', compression=zipfile.ZIP_DEFLATED) as z:
    for path in sorted(dest.rglob('*')):
        z.write(path, 'VODKA-Boreal/' + path.relative_to(dest).as_posix())
sums = archive.with_name('SHA256SUMS.txt')
sums.write_text(hashlib.sha256(archive.read_bytes()).hexdigest() + '  ' + archive.name + '\n')
print(archive, sums)
PYTHON
