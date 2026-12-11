#!/usr/bin/env python3
# Generate `THIRD_PARTY_LICENSE.HTML` for this project.
# Main command:
#   cargo about generate about.hbs --config about.toml --workspace --fail -o THIRD_PARTY_LICENSE.HTML

from pathlib import Path
import subprocess
import sys

PROJECT_ROOT = Path(__file__).resolve().parent.parent
TEMPLATE_FILE = PROJECT_ROOT / "about.hbs"
CONFIG_FILE = PROJECT_ROOT / "about.toml"
OUTPUT_FILE = PROJECT_ROOT / "THIRD_PARTY_LICENSE.HTML"


def main() -> int:
    print(f"Checking licenses and generating {OUTPUT_FILE.name}.")

    command = [
        "cargo",
        "about",
        "generate",
        str(TEMPLATE_FILE),
        "--config",
        str(CONFIG_FILE),
        "--workspace",
        "--fail",
        "-o",
        str(OUTPUT_FILE),
    ]

    result = subprocess.run(command, cwd=PROJECT_ROOT)
    if result.returncode != 0:
        print(f"cargo about failed with exit code {result.returncode}", file=sys.stderr)
    return result.returncode


if __name__ == "__main__":
    sys.exit(main())
