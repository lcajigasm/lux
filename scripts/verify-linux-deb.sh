#!/usr/bin/env bash
# Verify a trusted release in a private X11 display. No system install.
set -euo pipefail

[[ $# == 3 ]] || { echo "usage: $0 PACKAGE.deb VERSION EXPECTED_SHA256" >&2; exit 2; }
[[ $(uname -s) == Linux ]] || { echo "requires Linux" >&2; exit 2; }
for tool in dpkg-deb desktop-file-validate sha256sum xvfb-run xdotool xclip timeout; do
  command -v "$tool" >/dev/null || { echo "missing $tool" >&2; exit 2; }
done
deb=$(realpath "$1")
version=${2#v}
sha=$3
[[ $sha =~ ^[0-9a-f]{64}$ && $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]
[[ $(sha256sum "$deb" | cut -d' ' -f1) == "$sha" ]] || { echo "SHA-256 mismatch" >&2; exit 1; }
[[ $(dpkg-deb -f "$deb" Package) == lux ]]
[[ $(dpkg-deb -f "$deb" Version) == "$version" ]]
[[ $(dpkg-deb -f "$deb" Architecture) == amd64 ]]
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
dpkg-deb -x "$deb" "$tmp/root"
share=$tmp/root/usr/share
desktop=$share/applications/lux.desktop
desktop-file-validate "$desktop"
grep -Fxq 'Exec=lux %F' "$desktop"
grep -Fxq 'MimeType=text/plain;' "$desktop"
[[ -s $share/icons/hicolor/256x256/apps/lux.png ]]
(
  cd "$share/lux/fonts"
  sha256sum -c SHA256SUMS
  while read -r _ font; do
    [[ -s ${font%/*}/OFL.txt ]]
  done < SHA256SUMS
)
export HOME=$tmp/home XDG_CONFIG_HOME=$tmp/config XDG_DATA_HOME=$tmp/data XDG_RUNTIME_DIR=$tmp/run
mkdir -m 700 "$HOME" "$XDG_CONFIG_HOME" "$XDG_DATA_HOME" "$XDG_RUNTIME_DIR"
export PATH="$tmp/root/usr/bin:$PATH"
[[ $(command -v lux) == "$tmp/root/usr/bin/lux" ]]
[[ $(lux --version) == "lux $version" ]]
unset WAYLAND_DISPLAY
# Starting our own X server keeps all keystrokes and clipboard operations
# off the caller's display. No window manager is required.
xvfb-run -a -s '-screen 0 1280x900x24' bash -seu <<'GUI'
set -o pipefail
cd "$HOME" || exit
file="$HOME/lux smoke.txt"
printf old > "$file"
printf 'Lux café — 東京' > expected
pid=
stop() {
  if [[ -n $pid ]]; then
    kill "$pid" 2>/dev/null || true
    wait "$pid" 2>/dev/null || true
    pid=
  fi
}
trap stop EXIT
launch() {
  lux "$file" >window.log 2>&1 &
  pid=$!
  window=$(timeout 30 xdotool search --sync --onlyvisible --all --pid "$pid" --name 'lux smoke[.]txt' | head -1) ||
    { cat window.log >&2; exit 1; }
  xdotool windowfocus --sync "$window"
}
launch
xclip -selection clipboard -in < expected
xdotool key --delay 100 ctrl+a ctrl+v ctrl+s
timeout 15 bash -c 'until cmp -s expected "$1"; do sleep 0.1; done' _ "$file"
stop
printf sentinel | xclip -selection clipboard -in
launch
xdotool key --delay 100 ctrl+a ctrl+c
timeout 15 bash -c 'until xclip -selection clipboard -out | cmp -s expected -; do sleep 0.1; done'
stop
GUI
printf 'PASS Linux %s %s: metadata, fonts, X11 clipboard, save and reopen\n' "$version" "$sha"
