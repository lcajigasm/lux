#!/usr/bin/env bash
# Run on a dedicated, unlocked Mac with Accessibility permission.
# LUX_PERF_RUNS=10 LUX_PERF_STRESS=1 bash scripts/perf-reference.sh
# Optional LUX_PERF_CALIBRATION points to a JSON object with "machine" copied
# from a validated manifest and "rows" listing only repeatable metric names.
# Hosted CI records budget misses without enforcing them. Each cold sample is
# a new process, not a flush of system caches. Warm opens use an existing window.
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"
# shellcheck source=scripts/macos-drive.sh
source scripts/macos-drive.sh
runs="${LUX_PERF_RUNS:-10}"
[[ "$runs" =~ ^[1-9][0-9]*$ && "$runs" -ge 3 ]] || { echo "need at least three runs" >&2; exit 2; }
# Check permissions before sending any events.
ps -o rss= -p "$$" >/dev/null
sysctl -n machdep.cpu.brand_string >/dev/null
bash scripts/stage-lux-app.sh --release
drive_init "$root/target/Lux.app"
trap 'drive_stop; rm -rf "$DRIVE_WORK"' EXIT
export XDG_DATA_HOME="$DRIVE_WORK/data" XDG_CONFIG_HOME="$DRIVE_WORK/config"
export XDG_CACHE_HOME="$DRIVE_WORK/cache"
mkdir -p "$XDG_DATA_HOME" "$XDG_CONFIG_HOME" "$XDG_CACHE_HOME"
# macOS preferences also read HOME. Keep shell overrides, plugins and
# personal settings out of the samples without changing the build environment.
mkdir -p "$DRIVE_WORK/home"
launch_sample() {
  HOME="$DRIVE_WORK/home" drive_launch "$@"
}
out="$(mktemp -d "$root/target/perf-reference-XXXXXXXX")"
echo "Evidence: $out"
inputs="$DRIVE_WORK/fixtures"
prepare=(--prepare "$inputs")
if [[ "${LUX_PERF_STRESS:-0}" == 1 ]]; then prepare+=(--stress); fi
python3 scripts/perf_reference.py "$out" "${prepare[@]}"
gzip -n -9 -c target/release/lux | wc -c > "$out/gzip-bytes.txt"
# Compile once. Invoking the Swift interpreter between wheel packets distorts
# the workload and may let the indexer finish before we send the first key.
swiftc /tmp/lux-drive.swift -o "$DRIVE_WORK/send"
send_event() {
  drive_focus
  "$DRIVE_WORK/send" "$@"
}

# The real terminal session starts a bounded stream instead of a login shell.
cat > "$DRIVE_WORK/stream" <<'PY'
#!/usr/bin/env python3
import time
for i in range(1200):
    print(f"terminal line {i}", flush=True)
    time.sleep(0.01)
PY
chmod +x "$DRIVE_WORK/stream"

capture() {
  drive_dump
  cp "$DRIVE_PROBE" "$run/$1.txt"
}

rss() {
  local amount
  amount="$(ps -o rss= -p "$DRIVE_PID" | tr -d ' ')"
  [[ "$amount" =~ ^[1-9][0-9]*$ ]]
  printf '%s=%s\n' "$1" "$amount" >> "$run/rss.txt"
}

measure_open() {
  local size="$1" file="$inputs/open-$1.txt"
  launch_sample "$inputs/empty.txt" --bench-open "$file"
  grep -q '^Lux: first frame ' "$DRIVE_LOG"
  if [[ "$size" == 100 ]]; then rss before; fi
  kill -USR2 "$DRIVE_PID"
  for _ in {1..120}; do
    if grep -q '^Lux: buffer frame ' "$DRIVE_LOG"; then break; fi
    kill -0 "$DRIVE_PID"
    sleep 0.25
  done
  cp "$DRIVE_LOG" "$run/open-$size.log"
  grep -q '^Lux: buffer frame ' "$DRIVE_LOG"
  sleep 0.3
  if [[ "$size" == 100 ]]; then rss after; fi
  capture "open-$size"
  [[ "$(drive_field active_path)" == "$file" ]]
  drive_stop
}

measure_tabs() {
  launch_sample "$inputs/tab-9.txt" "$inputs"/tab-[0-8].txt
  for _ in {1..40}; do
    drive_dump
    if [[ "$(drive_field tabs)" == 10 ]]; then break; fi
    sleep 0.25
  done
  [[ "$(drive_field tabs)" == 10 ]]
  sleep 2
  rss ten
  cp "$DRIVE_PROBE" "$run/ten.txt"
  # Closing the very last tab quits Lux. Keep one empty document alive so
  # retained RSS measures the same process after closing all ten fixtures.
  send_event tap 45 cmd
  drive_dump
  [[ "$(drive_field tabs)" == 11 ]]
  for _ in {1..10}; do
    send_event tap 18 cmd
    drive_dump
    [[ "$(drive_field active_path)" == "$inputs"/tab-?.txt ]]
    send_event tap 13 cmd
  done
  sleep 2
  capture closed
  [[ "$(drive_field tabs)" == 1 && -z "$(drive_field tab_paths)" ]]
  rss closed
  drive_stop
}

measure_keys() {
  local mode="$1" file="$inputs/lines-20000.txt" token=abcdefghijklmnopqrstuvwxyz0123456789
  case "$mode" in
    recovery) file="$inputs/recovery.rs"; token="{$token"; launch_sample "$file" ;;
    index) launch_sample "$file" "$inputs/project" ;;
    terminal)
      SHELL="$DRIVE_WORK/stream" launch_sample "$file"
      send_event tap 50 ctrl
      sleep 0.3
      send_event tap 53 ''
      ;;
    plain) launch_sample "$file" ;;
  esac
  capture "$mode-before"
  [[ "$(drive_field active_path)" == "$file" ]]
  send_event chars "$token"
  sleep 0.3
  capture "$mode-after"
  cp "$DRIVE_LOG" "$run/$mode.log"
  drive_stop
}

measure_scroll() {
  local x y w h
  launch_sample "$inputs/lines-50000.txt"
  capture scroll-before
  [[ "$(drive_field active_path)" == "$inputs/lines-50000.txt" ]]
  read -r x y w h < <(swift /tmp/lux-find-window.swift "$DRIVE_OWNER")
  drive_focus
  for _ in {1..40}; do
    "$DRIVE_WORK/send" scroll "$((x+w/2))" "$((y+h/2))" -8
  done
  sleep 0.3
  capture scroll-after
  drive_stop
}

for ((j=1; j<=runs; j++)); do
  run="$out/run-$j"
  mkdir "$run"
  launch_sample "$inputs/empty.txt"
  cp "$DRIVE_LOG" "$run/cold.log"
  drive_stop
  measure_open 1
  measure_open 100
  measure_tabs
  measure_keys plain
  measure_scroll
  if [[ "${LUX_PERF_STRESS:-0}" == 1 ]]; then
    measure_keys recovery
    measure_keys terminal
    measure_keys index
  fi
done
if [[ -n "${LUX_PERF_CALIBRATION:-}" ]]; then
  python3 scripts/perf_reference.py "$out" --calibration "$LUX_PERF_CALIBRATION"
else
  python3 scripts/perf_reference.py "$out"
fi
