#!/usr/bin/env bash
# Real macOS window, keyboard input, session files and OS file notifications.
# The separate close-root.sh scenario exercises the final sidebar close button.
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"
# shellcheck source=scripts/macos-drive.sh
source "$root/scripts/macos-drive.sh"
[[ "$(uname -s)" == Darwin ]] || exit 1
app="$(bash "$root/scripts/stage-lux-app.sh")"
drive_init "$app"

mkdir -p "$root/docs/evidence"
report="$root/docs/evidence/data-safety.txt"
: > "$report"
export HOME="$DRIVE_WORK/home" XDG_DATA_HOME="$DRIVE_WORK/data"
export XDG_CONFIG_HOME="$DRIVE_WORK/config" XDG_CACHE_HOME="$DRIVE_WORK/cache"
project="$DRIVE_WORK/project"
file="$project/a.txt"
other="$project/b.txt"
mkdir -p "$project" "$HOME"
trap 'drive_stop; chmod u+w "$project"' EXIT

pass() { echo "PASS $*" | tee -a "$report"; }
fail() {
  echo "FAIL $*" | tee -a "$report" >&2
  if [[ -f "$DRIVE_PROBE" ]]; then
    grep -E '^(text|dirty|tabs|replace_.*|conflict_prompt|document_message|active_path)=' \
      "$DRIVE_PROBE" | tee -a "$report" >&2 || true
  fi
  tail -20 "$DRIVE_LOG" >&2 || true
  exit 1
}
wait_field() {
  local field="$1" expected="$2" value="" attempt
  for attempt in {1..60}; do
    drive_dump || fail "No response while waiting for $field"
    value="$(drive_field "$field")"
    if [[ "$value" == "$expected" ]]; then
      return 0
    fi
    sleep 0.1
  done
  fail "$field expected '$expected', got '$value'"
}
check_buffer() {
  wait_field text "$1"
  [[ "$(drive_field dirty)" == "$2" ]] || fail "Wrong dirty state for $1"
}
check_disk() {
  cmp -s "$file" <(printf '%s' "$1") || fail "Unexpected bytes in a.txt"
  cmp -s "$other" <(printf '%s' 'needle two') || fail "Unexpected bytes in b.txt"
}

printf '%s' 'needle one' > "$file"
printf '%s' 'needle two' > "$other"
drive_launch "$file" "$project"
check_buffer 'needle one' 0
drive_key tap 4 cmd,shift # Replace in Files
wait_field project_search 1
drive_key chars needle
wait_field replace_matches 2
drive_key tap 48 none # Where
drive_key tap 48 none # Replace
drive_key chars changed
wait_field replace_hunks 2
drive_key tap 53 none # Escape before applying
wait_field project_search 0
check_buffer 'needle one' 0
check_disk 'needle one'
pass 'Cancelling a populated project replacement preserved both files'

# Confirm the watcher is live before exercising its dirty-buffer path.
printf '%s' external > "$file"
check_buffer external 0
drive_key tap 0 cmd
drive_key chars localdraft
check_buffer localdraft 1
check_disk external
pass 'Clean buffer followed an external edit'

# A non-writable parent defeats atomic save even when the file is writable.
chmod u-w "$project"
[[ ! -w "$project" ]] || fail "Fixture directory is still writable"
drive_key tap 1 cmd
for attempt in {1..60}; do
  drive_dump || fail "No response after Cmd+S"
  [[ "$(drive_field document_message)" == "Cannot save "* ]] && break
  sleep 0.1
done
[[ "$(drive_field document_message)" == "Cannot save "* ]] || fail "Expected an explicit save failure"
chmod u+w "$project"
check_buffer localdraft 1
check_disk external
pass 'A failed save left the draft dirty and disk bytes untouched'

# Crash only the child we launched, after the real debounce worker has
# checkpointed the dirty tab. Never synthesize or modify a session.
python3 - "$XDG_DATA_HOME/lux/sessions" "$file" <<'PY'
import json
from pathlib import Path
import sys
import time

sessions, original = map(Path, sys.argv[1:])
deadline = time.monotonic() + 15
while time.monotonic() < deadline:
    for path in sessions.glob("*.json"):
        for tab in json.loads(path.read_text()).get("tabs", []):
            if (tab.get("draft_text") == "localdraft" and tab.get("is_dirty")
                    and Path(tab["path"]).resolve() == original.resolve()):
                sys.exit(0)
    time.sleep(0.1)
sys.exit("No checkpoint for the dirty file")
PY
kill -KILL "$DRIVE_PID"
wait "$DRIVE_PID" 2>/dev/null || true
DRIVE_PID=""
drive_launch "$project"
check_buffer localdraft 1
check_disk external
pass 'After a forced exit the project restored the unsaved draft'

# A fresh edit after restore also exercises the watcher's dirty registration.
drive_key tap 0 cmd
drive_key chars afterrestore
check_buffer afterrestore 1
printf '%s' incoming > "$file"
wait_field conflict_prompt 1
check_buffer afterrestore 1
check_disk incoming
pass 'An external edit raised a conflict and kept both versions'
