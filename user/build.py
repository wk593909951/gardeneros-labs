import os
from pathlib import Path
import subprocess
import tempfile


BASE_ADDRESS = 0x80400000
APP_SIZE_LIMIT = 0x20000
LINKER_BASE = f"BASE_ADDRESS = {BASE_ADDRESS:#x};"

root = Path(__file__).resolve().parent
template = (root / "src/linker.ld").read_text(encoding="utf-8")
apps = sorted((root / "src/bin").glob("*.rs"))
if template.count(LINKER_BASE) != 1:
    raise SystemExit("Expected one BASE_ADDRESS in src/linker.ld")
if not apps:
    raise SystemExit("No Rust applications found in src/bin")

with tempfile.TemporaryDirectory(prefix="gardeneros-linker-") as directory:
    for index, app in enumerate(apps):
        address = BASE_ADDRESS + index * APP_SIZE_LIMIT
        linker = Path(directory) / f"{app.stem}.ld"
        linker.write_text(
            template.replace(LINKER_BASE, f"BASE_ADDRESS = {address:#x};"),
            encoding="utf-8",
        )
        # Select this script instead of the default -Tsrc/linker.ld.
        env = os.environ.copy()
        env["CARGO_ENCODED_RUSTFLAGS"] = f"-C\x1flink-arg=-T{linker}"
        subprocess.run(
            ["cargo", "build", "--release", "--locked", "--offline", "--bin", app.stem],
            cwd=root,
            env=env,
            check=True,
        )
        print(f"[build.py] {app.stem}: linked at {address:#x}", flush=True)
