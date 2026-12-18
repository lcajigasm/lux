#!/usr/bin/env bash
# Zero-trust Gatekeeper, Developer ID code-signing, Apple notarization, and
# stapling verifier for a Lux macOS disk image (.dmg).
#
# Usage: scripts/verify-macos-dmg.sh <dmg_path> [expected_version]
#
# Fails non-zero on ANY unsigned, ad-hoc, unnotarized, unstapled, non-universal,
# or Gatekeeper-rejected artifact — including after copying Lux.app out of the
# DMG and applying com.apple.quarantine (simulating a browser or Homebrew Cask
# download).
set -euo pipefail

if [[ $# -lt 1 || $# -gt 2 ]]; then
  echo "Usage: $0 <dmg_path> [expected_version]" >&2
  exit 2
fi

dmg_path="$1"
expected_version="${2:-}"
expected_version="${expected_version#v}"
app_name="Lux.app"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "Error: verify-macos-dmg.sh must run on macOS." >&2
  exit 1
fi

if [[ ! -s "$dmg_path" ]]; then
  echo "Error: DMG missing or empty: $dmg_path" >&2
  exit 1
fi

if ! command -v syspolicy_check >/dev/null 2>&1; then
  echo "Error: syspolicy_check is not available on this macOS host." >&2
  exit 1
fi

mounted=""
quarantine_tmp=""
cleanup() {
  if [[ -n "${mounted:-}" ]]; then
    hdiutil detach "$mounted" -force >/dev/null 2>&1 || true
  fi
  if [[ -n "${quarantine_tmp:-}" ]]; then
    rm -rf "$quarantine_tmp"
  fi
}
trap cleanup EXIT

assert_contains() {
  local label="$1"
  local haystack="$2"
  local pattern="$3"
  if ! grep -Eq "$pattern" <<< "$haystack"; then
    echo "Error: [$label] failed assertion: expected pattern '$pattern'" >&2
    printf '%s\n' "$haystack" >&2
    exit 1
  fi
}

assert_not_contains() {
  local label="$1"
  local haystack="$2"
  local pattern="$3"
  if grep -Eq "$pattern" <<< "$haystack"; then
    echo "Error: [$label] failed assertion: forbidden pattern '$pattern'" >&2
    printf '%s\n' "$haystack" >&2
    exit 1
  fi
}

echo "=== Verifying signed & notarized DMG: $dmg_path ==="

# 1. Verify DMG signature, Developer ID authority, timestamp, and stapled ticket.
echo "--> [1/6] Checking DMG code signature..."
codesign --verify --strict --verbose=2 "$dmg_path"
dmg_sig="$(codesign -dv --verbose=4 "$dmg_path" 2>&1)"
assert_not_contains "DMG codesign" "$dmg_sig" '^Signature=adhoc$'
assert_contains "DMG codesign" "$dmg_sig" '^Authority=Developer ID Application:'
assert_contains "DMG codesign" "$dmg_sig" '^TeamIdentifier=[A-Z0-9]+$'
assert_contains "DMG codesign" "$dmg_sig" '^Timestamp='
assert_contains "DMG codesign" "$dmg_sig" '^Notarization Ticket=stapled$'

echo "--> [2/6] Checking DMG notarization ticket & Gatekeeper assessment..."
xcrun stapler validate "$dmg_path"
dmg_spctl="$(spctl --assess --type open --context context:primary-signature -vv "$dmg_path" 2>&1)"
echo "$dmg_spctl"
assert_contains "DMG spctl" "$dmg_spctl" 'accepted'
assert_contains "DMG spctl" "$dmg_spctl" 'source=Notarized Developer ID'

# 2. Mount DMG read-only and verify structure.
echo "--> [3/6] Mounting DMG read-only..."
mount_output="$(hdiutil attach -nobrowse -readonly "$dmg_path")"
mounted="$(printf '%s\n' "$mount_output" | grep -o '/Volumes/[^	]*' | head -n 1)"
if [[ -z "$mounted" || ! -d "$mounted" ]]; then
  echo "Error: failed to mount DMG: $dmg_path" >&2
  echo "$mount_output" >&2
  exit 1
fi
echo "    Mounted at: $mounted"

mounted_app="$mounted/$app_name"
if [[ ! -d "$mounted_app" ]]; then
  echo "Error: $app_name missing inside mounted DMG ($mounted)" >&2
  exit 1
fi
if [[ ! -L "$mounted/Applications" ]]; then
  echo "Error: /Applications symlink missing inside mounted DMG ($mounted)" >&2
  exit 1
fi

if [[ -n "$expected_version" ]]; then
  plist="$mounted_app/Contents/Info.plist"
  short_ver="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$plist")"
  bundle_ver="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleVersion' "$plist")"
  if [[ "$short_ver" != "$expected_version" || "$bundle_ver" != "$expected_version" ]]; then
    echo "Error: Info.plist version mismatch (Short=$short_ver, Bundle=$bundle_ver, expected=$expected_version)" >&2
    exit 1
  fi
  echo "    Info.plist version verified: $short_ver"
fi

# 3. Verify Lux.app bundle signature, hardened runtime, and every Mach-O inside it.
echo "--> [4/6] Checking Lux.app signature, hardened runtime, and all Mach-O binaries..."
codesign --verify --deep --strict --verbose=2 "$mounted_app"
app_sig="$(codesign -dv --verbose=4 "$mounted_app" 2>&1)"
assert_not_contains "Lux.app codesign" "$app_sig" '^Signature=adhoc$'
assert_contains "Lux.app codesign" "$app_sig" '^Authority=Developer ID Application:'
assert_contains "Lux.app codesign" "$app_sig" '^TeamIdentifier=[A-Z0-9]+$'
assert_contains "Lux.app codesign" "$app_sig" 'flags=.*\(runtime\)'
assert_contains "Lux.app codesign" "$app_sig" '^Timestamp='
assert_contains "Lux.app codesign" "$app_sig" '^Notarization Ticket=stapled$'

macho_count=0
while IFS= read -r -d '' candidate; do
  description="$(file -b "$candidate")"
  if grep -q 'Mach-O' <<< "$description"; then
    macho_count=$((macho_count + 1))
    echo "    Checking Mach-O: ${candidate#"$mounted_app"/}"
    codesign --verify --strict --verbose=2 "$candidate"
    bin_sig="$(codesign -dv --verbose=4 "$candidate" 2>&1)"
    assert_not_contains "$candidate" "$bin_sig" '^Signature=adhoc$'
    assert_contains "$candidate" "$bin_sig" '^Authority=Developer ID Application:'
    assert_contains "$candidate" "$bin_sig" '^TeamIdentifier=[A-Z0-9]+$'
    assert_contains "$candidate" "$bin_sig" 'flags=.*\(runtime\)'
    assert_contains "$candidate" "$bin_sig" '^Timestamp='

    archs="$(lipo -archs "$candidate")"
    if [[ "$archs" != *arm64* || "$archs" != *x86_64* ]]; then
      echo "Error: $candidate is not universal (arm64 + x86_64): $archs" >&2
      exit 1
    fi

    libs="$(otool -L "$candidate")"
    if grep -Eq '(/opt/homebrew/|/usr/local/|/Users/)' <<< "$libs"; then
      echo "Error: $candidate links against non-system libraries:" >&2
      echo "$libs" >&2
      exit 1
    fi
  fi
done < <(find "$mounted_app" -type f -print0)

if (( macho_count < 2 )); then
  echo "Error: expected at least 2 Mach-O binaries (GUI + CLI) inside Lux.app, found $macho_count" >&2
  exit 1
fi

# 4. Verify stapled notarization ticket and Gatekeeper on mounted Lux.app.
echo "--> [5/6] Checking mounted Lux.app stapler, spctl, and syspolicy_check..."
xcrun stapler validate "$mounted_app"
app_spctl="$(spctl --assess --type execute -vv "$mounted_app" 2>&1)"
echo "$app_spctl"
assert_contains "Mounted Lux.app spctl" "$app_spctl" 'accepted'
assert_contains "Mounted Lux.app spctl" "$app_spctl" 'source=Notarized Developer ID'
syspolicy_check distribution "$mounted_app"

# 5. Simulate real user / Homebrew Cask installation: copy Lux.app out of DMG,
#    detach the DMG, apply com.apple.quarantine, and re-verify Gatekeeper.
echo "--> [6/6] Simulating quarantined standalone Lux.app install (browser / Homebrew Cask)..."
quarantine_tmp="$(mktemp -d)"
standalone_app="$quarantine_tmp/$app_name"
ditto "$mounted_app" "$standalone_app"

hdiutil detach "$mounted"
mounted=""

quarantine_val="0081;$(printf '%x' "$(date +%s)");Safari;"
xattr -r -w com.apple.quarantine "$quarantine_val" "$standalone_app"

codesign --verify --deep --strict --verbose=2 "$standalone_app"
xcrun stapler validate "$standalone_app"
q_spctl="$(spctl --assess --type execute -vv "$standalone_app" 2>&1)"
echo "$q_spctl"
assert_contains "Quarantined Lux.app spctl" "$q_spctl" 'accepted'
assert_contains "Quarantined Lux.app spctl" "$q_spctl" 'source=Notarized Developer ID'
syspolicy_check distribution "$standalone_app"

cli_version="$("$standalone_app/Contents/SharedSupport/bin/lux" --version)"
if [[ -n "$expected_version" && "$cli_version" != "lux $expected_version" ]]; then
  echo "Error: bundled CLI reports $cli_version, expected lux $expected_version" >&2
  exit 1
fi
case "$cli_version" in
  lux\ *) echo "    CLI verified: $cli_version" ;;
  *)
    echo "Error: unexpected CLI --version output: $cli_version" >&2
    exit 1
    ;;
esac

echo "=== PASS: $dmg_path is Developer ID signed, hardened-runtime, notarized, stapled, and Gatekeeper-approved ==="
