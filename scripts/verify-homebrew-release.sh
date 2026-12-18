#!/usr/bin/env bash
# Read-only post-release check. Run after the tap Update job has pushed.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
version="$(awk -F'"' '/^version = / {print $2; exit}' Cargo.toml)"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || exit 2
[[ "$(uname -s)" == Darwin ]] || { echo "Requires macOS" >&2; exit 2; }
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
repo=lcajigasm/lux
asset=lux-macos-universal.dmg
latest="$(gh api "repos/$repo/releases/latest" --jq .tag_name)"
if [[ "$latest" != "v$version" ]]; then
  echo "Expected v$version, found $latest on GitHub" >&2
  exit 1
fi
gh api repos/lcajigasm/homebrew-tap/contents/Casks/lux.rb \
  -H 'Accept: application/vnd.github.raw+json' > "$tmp/lux.rb"
grep -Fxq "  version \"$version\"" "$tmp/lux.rb" || {
  echo "The tap has not published $version" >&2
  exit 1
}
grep -Fxq '  url "https://github.com/lcajigasm/lux/releases/download/v#{version}/lux-macos-universal.dmg"' "$tmp/lux.rb" || {
  echo "Unexpected cask URL" >&2
  exit 1
}
gh release download "$latest" --repo "$repo" --dir "$tmp" -p "$asset" -p SHA256SUMS
digest="$(shasum -a 256 "$tmp/$asset" | awk '{print $1}')"
published="$(awk '$2=="./lux-macos-universal.dmg" || $2=="lux-macos-universal.dmg" {print $1}' "$tmp/SHA256SUMS")"
[[ "$digest" == "$published" ]] || { echo "Release checksum mismatch" >&2; exit 1; }
grep -Fxq "  sha256 \"$digest\"" "$tmp/lux.rb" || { echo "Cask checksum mismatch" >&2; exit 1; }
bash scripts/verify-macos-dmg.sh "$tmp/$asset" "$version"
echo "Verified $latest on GitHub and lcajigasm/tap/lux ($digest)"
