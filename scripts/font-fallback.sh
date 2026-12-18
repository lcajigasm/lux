#!/usr/bin/env bash
# P-03: Pixel-check box drawing, CJK, color emoji, and dynamic CoreText
# fallback glyphs at 1x and 2x scale on both dark (system SF Mono) and
# light (bundled JetBrains Mono) themes.
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"
# shellcheck source=scripts/macos-drive.sh
source "$root/scripts/macos-drive.sh"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "font-fallback runs on macOS. This host is $(uname -s)." >&2
  exit 1
fi

real_home="$HOME"
test_home="$(mktemp -d)"
mkdir -p "$test_home/.config/lux"

out="$root/docs/evidence/font-fallback"
mkdir -p "$out"
rm -f "$out"/*.png "$out"/*.txt

app="$(HOME="$real_home" bash "$root/scripts/stage-lux-app.sh")"
drive_init "$app"
cleanup() {
  drive_stop
  rm -rf "$test_home"
}
trap cleanup EXIT

fixture="$DRIVE_WORK/fallback-fixture.txt"
cat > "$fixture" << 'EOF'
ASCII: abcdefghij 0123456789
BOX1:  ┌─┬─┐ ╔═╦═╗
BOX2:  │ │ │ ║ ║ ║
BOX3:  ├─┼─┤ ╠═╬═╣
BOX4:  └─┴─┘ ╚═╩═╝
CJK:   日本語テスト 漢字ひらがなカタカナ 한글테스트
EMOJI: 🚀 🔥 ✅ 🎉 🦀 💻 ☀️ ❤️
DYN:   สวัสดี مرحبا नमस्ते שלום ∮
EOF

capture_pair() {
  local label="$1" theme="$2" font_family="$3"
  python3 - "$test_home/.config/lux/settings.json" "$theme" "$font_family" << 'PY'
import json, sys
path, theme, family = sys.argv[1], sys.argv[2], sys.argv[3]
cfg = {
    "workbench.colorTheme": theme,
    "editor.fontSize": 14.0,
}
if family:
    cfg["editor.fontFamily"] = family
with open(path, "w") as f:
    json.dump(cfg, f, indent=2)
PY

  local old_home="$HOME"
  export HOME="$test_home"
  for scale in 1 2; do
    local png="$out/${label}-${scale}x.png"
    rm -f "$png"
    drive_launch "$fixture" --snapshot-scale "$scale" --snapshot-on-usr1 "$png"
    # Give coverage faces and dynamic CoreText fallback worker time to settle.
    sleep 1.2
    drive_geometry
    printf '%s %s\n' "$DRIVE_CONTENT_W" "$DRIVE_CONTENT_H" > "$png.size"
    kill -USR1 "$DRIVE_PID"
    for _ in $(seq 1 40); do
      [[ -s "$png" ]] && break
      sleep 0.1
    done
    if [[ ! -s "$png" ]]; then
      echo "FAIL ${label} ${scale}x: snapshot was not written" >&2
      exit 1
    fi
  done
  drive_stop
  export HOME="$old_home"

  python3 "$root/scripts/font_fallback_pixels.py" \
    "$label" "$out/${label}-1x.png" "$out/${label}-2x.png" | tee -a "$out/report.txt"
}

capture_pair "lux-dark-system" "Lux Dark" ""
capture_pair "lux-light-jetbrains" "Lux Light" "JetBrains Mono"
echo "ALL P-03 FONT FALLBACK PIXEL CHECKS PASSED" | tee -a "$out/report.txt"
