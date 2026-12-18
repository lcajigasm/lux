"""Bound Launch Services calls for optional third-party window comparisons."""

import subprocess
import sys


def main():
    try:
        return subprocess.run(sys.argv[1:], timeout=20, check=False).returncode
    except subprocess.TimeoutExpired:
        print(f"Timed out after 20s: {sys.argv[1]}", file=sys.stderr)
        return 124


if __name__ == "__main__":
    sys.exit(main())
