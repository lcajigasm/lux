#!/usr/bin/env bash
# CI guard ensuring every macOS release path remains fail-closed for Developer ID
# signing, Apple notarization, stapling, and Gatekeeper verification.
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"

echo "--> Checking shell syntax of macOS release scripts..."
for script in \
  scripts/setup-macos-signing.sh \
  scripts/package-macos.sh \
  scripts/verify-macos-dmg.sh \
  scripts/check-release-signing.sh
do
  bash -n "$script"
done

python3 - <<'PYEOF'
import sys
from pathlib import Path

errors: list[str] = []

workflows_dir = Path(".github/workflows")
for wf in sorted(workflows_dir.glob("*.yml")):
    text = wf.read_text()
    builds_dmg = "package-macos.sh" in text
    uploads_dmg = "lux-macos-universal.dmg" in text and (
        "gh release create" in text
        or "gh release upload" in text
        or "action-gh-release" in text
    )
    if not (builds_dmg or uploads_dmg):
        continue

    if "setup-macos-signing.sh" not in text:
        errors.append(f"{wf}: builds/uploads DMG without scripts/setup-macos-signing.sh")
    if 'LUX_REQUIRE_SIGNING: "1"' not in text and "LUX_REQUIRE_SIGNING=1" not in text:
        errors.append(f"{wf}: builds/uploads DMG without LUX_REQUIRE_SIGNING=1")
    if "verify-macos-dmg.sh" not in text:
        errors.append(f"{wf}: builds/uploads DMG without scripts/verify-macos-dmg.sh")
    else:
        verify_pos = text.find("verify-macos-dmg.sh")
        for marker in ("gh release create", "gh release upload", "action-gh-release"):
            pos = text.find(marker)
            if pos != -1 and pos < verify_pos:
                # In release.yml, action-gh-release only uploads Linux assets after
                # ensuring the signed DMG already exists or was verified in the macOS job.
                if wf.name == "release.yml" and marker == "action-gh-release":
                    continue
                errors.append(
                    f"{wf}: '{marker}' appears before scripts/verify-macos-dmg.sh"
                )

pkg = Path("scripts/package-macos.sh").read_text()
for required in (
    "LUX_REQUIRE_SIGNING",
    "notarytool submit",
    "stapler staple",
    "stapler validate",
    "verify-macos-dmg.sh",
):
    if required not in pkg:
        errors.append(f"scripts/package-macos.sh: missing required safeguard '{required}'")

verify = Path("scripts/verify-macos-dmg.sh").read_text()
for required in (
    "codesign --verify",
    "Developer ID Application:",
    "\\(runtime\\)",
    "Timestamp=",
    "stapler validate",
    "spctl --assess",
    "Notarized Developer ID",
    "syspolicy_check distribution",
    "com.apple.quarantine",
):
    if required not in verify:
        errors.append(f"scripts/verify-macos-dmg.sh: missing required Gatekeeper check '{required}'")

if errors:
    print("check-release-signing: FAILED", file=sys.stderr)
    for err in errors:
        print(f"  - {err}", file=sys.stderr)
    sys.exit(1)

print("check-release-signing: all macOS release workflows and scripts enforce signing, notarization, and Gatekeeper verification.")
PYEOF
