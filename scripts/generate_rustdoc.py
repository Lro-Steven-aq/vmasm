#!/usr/bin/env python3
import subprocess
import sys
from pathlib import Path

CRATES = [
    "vm_core",
    "vm_compiler",
    "vm_stdlib",
    "vm_runtime"
]

SCRIPT_DIR = Path(__file__).resolve().parent
WORKSPACE = SCRIPT_DIR.parent
DOC_PATH = WORKSPACE / "target" / "doc"

GENERATE_CMD = [
    "cargo",
    "doc",
    "--quiet",
    "--workspace",
    "--no-deps",
    "--document-private-items",
]


def main() -> int:
    """
    Generate it!
    """
    process = subprocess.run(
        GENERATE_CMD, 
        capture_output=True,
        cwd=WORKSPACE,
        text=True
    )
    if process.returncode == 0:
        print("Successfully Generating Rustdoc")
        print(f"See `help` in {DOC_PATH / "help.html"}")
        for crate in CRATES:
            print(f"See `{crate}` in {DOC_PATH / crate}")
    return process.returncode

if __name__ == "__main__":
    sys.exit(main())