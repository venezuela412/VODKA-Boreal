"""Package an existing, verified Boreal Win64 release with NSIS 3.11 on Linux."""
import argparse
import hashlib
from pathlib import Path
import re
import subprocess
import tempfile
import zipfile


ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("--sha256", required=True, help="published SHA-256 for the ZIP")
    parser.add_argument("--version", required=True, help="release version without the v")
    args = parser.parse_args()
    path = args.archive.resolve()
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+(?:-[a-zA-Z0-9.]+)?", args.version):
        parser.error("invalid version")
    if hashlib.sha256(path.read_bytes()).hexdigest() != args.sha256.lower():
        parser.error("ZIP does not match the published digest")

    with tempfile.TemporaryDirectory() as work:
        staging = Path(work)
        payload = staging / "VODKA-Boreal"
        with zipfile.ZipFile(path) as archive:
            names = []
            for entry in archive.infolist():
                parts = entry.filename.rstrip("/").split("/")
                if parts[0] != payload.name or any(
                    not re.fullmatch(r"[A-Za-z0-9_-][A-Za-z0-9_.-]*", part)
                    or part.endswith(".") for part in parts
                ):
                    parser.error(f"unexpected archive path: {entry.filename}")
                if not entry.is_dir():
                    names.append("\\".join(parts[1:]))
            if len(set(name.lower() for name in names)) != len(names):
                parser.error("duplicate ZIP entries")
            for name in ("vodka.exe", "vodka-launcher.exe", r"webview2\WebView2Loader.dll", "LICENSE"):
                if name not in names:
                    parser.error(f"missing {name}")
            archive.extractall(staging)

        manifest = staging / "uninstall-files.nsh"
        manifest.write_text("".join(f'Delete "$INSTDIR\\{name}"\n' for name in names), encoding="ascii")
        installer = staging / "VODKA-Boreal-Setup.exe"
        subprocess.run([
            "makensis", "-V2", "-WX", "-DBOREAL_SETUP_X64", f"-DVERSION={args.version}",
            f"-DPAYLOAD={payload}", f"-DICON={ROOT / 'launcher/src-tauri/icons/icon.ico'}",
            f"-DOUTFILE={installer}", f"-DUNINSTALL_FILES={manifest}",
            str(ROOT / "scripts/vodka-setup.nsi"),
        ], check=True)
        output = path.with_name(installer.name)
        data = installer.read_bytes()
        output.write_bytes(data)
        digest = hashlib.sha256(data).hexdigest()
        output.with_suffix(".exe.sha256").write_text(f"{digest}  {output.name}\n", encoding="ascii")
        print(output, digest)


if __name__ == "__main__":
    main()
