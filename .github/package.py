"""Package the native release build from the repository root."""

import os
import shutil
import subprocess
import tempfile
import tomllib
from pathlib import Path

with open("Cargo.toml", "rb") as manifest:
    version = tomllib.load(manifest)["package"]["version"]
tag = os.getenv("RELEASE_TAG")
if tag and tag.removeprefix("v") != version:
    raise SystemExit(f"Release tag {tag} does not match Cargo.toml version {version}")

rustc = subprocess.check_output(["rustc", "-vV"], text=True)
host = next(line.removeprefix("host: ") for line in rustc.splitlines() if line.startswith("host: "))
windows = "windows" in host
binary = "doko-dot.exe" if windows else "doko-dot"
name = f"doko-dot-{version}-{host}"
Path("dist").mkdir(exist_ok=True)
with tempfile.TemporaryDirectory() as temp:
    folder = Path(temp) / name
    folder.mkdir()
    for source in (Path("target/release") / binary, Path("README.md"), Path("LICENSE")):
        shutil.copy2(source, folder)
    shutil.make_archive(f"dist/{name}", "zip" if windows else "gztar", temp, name)
