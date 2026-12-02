"""Builds phai-dbstudio.monrak.net into target/site: this folder, the guide's pictures as the
page's screenshots (assets/shots), the installer from publish/ (files/), and release.json
describing it (version, file, size, SHA-256, date).

    python site/build.py            # then: bash site/deploy.sh
    python site/build.py --serve    # and preview it on http://localhost:8791/

The installer is made first through Phai Studio's Publish (publish/<name>-<version>-setup.exe).
Uploading keeps the server's storage/ folder (the download and visitor counts).
"""

import hashlib
import json
import re
import shutil
import subprocess
import sys
from datetime import datetime
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
OUT = ROOT / "target" / "site"
SKIP = {"build.py", "router.php", "deploy.sh", "storage", "__pycache__"}


def version():
    m = re.search(r'^version\s*=\s*"([^"]+)"', (ROOT / "Cargo.toml").read_text(encoding="utf-8"), re.M)
    return m.group(1)


def main():
    v = version()
    setup = ROOT / "publish" / f"Phai-Database-Studio-{v}-setup.exe"
    if not setup.exists():
        sys.exit(f"no {setup}: make it with Phai Studio's Publish first")
    if OUT.exists():
        shutil.rmtree(OUT)
    OUT.mkdir(parents=True)
    for p in HERE.iterdir():
        if p.name in SKIP:
            continue
        if p.is_dir():
            shutil.copytree(p, OUT / p.name)
        else:
            shutil.copy2(p, OUT / p.name)
    shots = OUT / "assets" / "shots"
    shots.mkdir(parents=True, exist_ok=True)
    for png in (ROOT / "guide").glob("*.png"):
        shutil.copy2(png, shots / png.name)
    (OUT / "files").mkdir()
    shutil.copy2(setup, OUT / "files" / setup.name)
    data = setup.read_bytes()
    release = {
        "version": v,
        "file": setup.name,
        "size": len(data),
        "sha256": hashlib.sha256(data).hexdigest(),
        "date": datetime.fromtimestamp(setup.stat().st_mtime).strftime("%Y-%m-%d"),
    }
    (OUT / "release.json").write_text(json.dumps(release, indent=2), encoding="utf-8")
    print(f"built {OUT}: {setup.name}, {len(data)} bytes")
    if "--serve" in sys.argv:
        php = shutil.which("php") or r"D:\DesktopServer\php82\php.exe"
        subprocess.run([php, "-S", "localhost:8791", "-t", str(OUT), str(HERE / "router.php")])


if __name__ == "__main__":
    main()
