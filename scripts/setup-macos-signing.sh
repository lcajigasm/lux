#!/usr/bin/env bash
# Configures an ephemeral macOS keychain with the Developer ID Application
# certificate and writes the App Store Connect API key for notarization.
# Fails closed if any required signing or notarization secret is missing,
# malformed, or yields no valid Developer ID Application identity.
set -euo pipefail

missing=()
for var in MACOS_CERT_P12 MACOS_CERT_PASSWORD APPLE_API_KEY_P8 APPLE_API_KEY_ID APPLE_API_ISSUER_ID; do
  if [[ -z "${!var:-}" ]]; then
    missing+=("$var")
  fi
done

if (( ${#missing[@]} > 0 )); then
  echo "::error::Missing required macOS signing/notarization secrets: ${missing[*]}. Refusing to build or publish an unsigned release." >&2
  exit 1
fi

work_dir="${RUNNER_TEMP:-$(mktemp -d)}"
cert_path="$work_dir/cert.p12"
key_path="$work_dir/AuthKey.p8"
keychain="$work_dir/signing.keychain-db"

cleanup_cert() {
  rm -f "$cert_path"
}
trap cleanup_cert EXIT

# Remove any leftover keychain from a retried step in the same workspace.
security delete-keychain "$keychain" >/dev/null 2>&1 || true

keychain_password="$(uuidgen)"
security create-keychain -p "$keychain_password" "$keychain"
security set-keychain-settings -lut 21600 "$keychain"
security unlock-keychain -p "$keychain_password" "$keychain"

printf '%s' "$MACOS_CERT_P12" | tr -d '[:space:]' | base64 --decode > "$cert_path"
security import "$cert_path" -k "$keychain" -P "$MACOS_CERT_PASSWORD" -T /usr/bin/codesign
rm -f "$cert_path"

security set-key-partition-list -S apple-tool:,apple: -s -k "$keychain_password" "$keychain" >/dev/null
security list-keychains -d user -s "$keychain" login.keychain-db

# Use the 40-hex SHA-1 fingerprint as the signing identity rather than the
# Common Name string: `security find-identity` octal-escapes non-ASCII
# characters (e.g. accented names), whereas the SHA-1 hash is unambiguous and
# pure ASCII for `codesign --sign`.
identities="$(security find-identity -v -p codesigning "$keychain")"
identity_sha1="$(printf '%s\n' "$identities" | awk '/"Developer ID Application:/ { print $2; exit }')"
if [[ ! "$identity_sha1" =~ ^[0-9A-Fa-f]{40}$ ]]; then
  echo "::error::No valid (non-expired, trusted) 'Developer ID Application' identity found in imported certificate." >&2
  echo "$identities" >&2
  exit 1
fi

echo "--> Valid Developer ID Application identity loaded (SHA-1: $identity_sha1)"
if command -v openssl >/dev/null 2>&1; then
  security find-certificate -c "Developer ID Application" -p "$keychain" \
    | openssl x509 -noout -subject -dates || true
fi

umask 077
printf '%s\n' "$APPLE_API_KEY_P8" > "$key_path"
chmod 600 "$key_path"
if ! grep -q "BEGIN PRIVATE KEY" "$key_path"; then
  echo "::error::APPLE_API_KEY_P8 does not look like a PEM PKCS#8 private key (.p8)." >&2
  rm -f "$key_path"
  exit 1
fi

if [[ -n "${GITHUB_ENV:-}" ]]; then
  {
    echo "MACOS_SIGN_IDENTITY=$identity_sha1"
    echo "MACOS_SIGN_KEYCHAIN=$keychain"
    echo "APPLE_API_KEY_PATH=$key_path"
    echo "LUX_REQUIRE_SIGNING=1"
  } >> "$GITHUB_ENV"
fi
