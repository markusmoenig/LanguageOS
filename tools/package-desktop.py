# SPDX-License-Identifier: MPL-2.0
"""Package the current portable binary without executing cross-compiled code."""
from pathlib import Path
import re
import subprocess
import sys
import json
import zipfile

targets = {
    "aarch64-apple-darwin": "macos-arm64",
    "x86_64-apple-darwin": "macos-x64",
    "x86_64-unknown-linux-gnu": "linux-x64",
    "x86_64-pc-windows-msvc": "windows-x64",
}
target = sys.argv[1]
platform = targets[target]
metadata = subprocess.check_output(["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"])
version = json.loads(metadata)["packages"][0]["version"]
revision = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
if not re.fullmatch(r"[\da-f]{40}", revision):
    raise SystemExit("Missing source revision")
name = "languageos.exe" if platform == "windows-x64" else "languageos"
binary = Path("target", target, "release", name)
out = Path("target", f"LanguageOS-{platform}.zip")
with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as archive:
    archive.write(binary, name)
    archive.write("LICENSE", "LICENSE")
    archive.write("data/fonts/gentium/OFL.txt", "Gentium-OFL.txt")
    archive.writestr("SOURCE.txt", f"LanguageOS {version} {platform}\n"
                     f"Source (MPL 2.0) https://github.com/markusmoenig/LanguageOS/tree/{revision}\n")
print(out)
