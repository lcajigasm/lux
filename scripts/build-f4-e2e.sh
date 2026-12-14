#!/usr/bin/env bash
# C-04: Interactive macOS verification of the Cmd+B -> F4 / Shift+F4 build flow.
# Opens a project with a `.sublime-build` file, runs the build with Cmd+B,
# steps through errors across files with F4 and Shift+F4, and verifies that
# F4 returns keyboard focus to the editor at the reported line and column
# without duplicating already-open tabs.
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"
# shellcheck source=scripts/macos-drive.sh
source "$root/scripts/macos-drive.sh"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "build-f4-e2e runs on macOS. This host is $(uname -s)." >&2
  exit 1
fi

out="$root/docs/evidence"
mkdir -p "$out"
report="$out/build-f4-e2e.txt"
: > "$report"

pass() { echo "PASS $1" | tee -a "$report"; }
fail() { echo "FAIL $1: $2" | tee -a "$report" >&2; exit 1; }

export LUX_PREBUILT=1
app="$(bash "$root/scripts/stage-lux-app.sh")"
drive_init "$app"
trap drive_stop EXIT

proj="$DRIVE_WORK/project"
mkdir -p "$proj"

cat > "$proj/a.rs" << 'EOF'
fn alpha() {
    let one = 1;
}
EOF

cat > "$proj/b.rs" << 'EOF'
fn beta() {
    let two = 2;
    let three = 3;
    let four = 4;
}
EOF

cat > "$proj/check.sublime-build" << 'EOF'
{
  "shell_cmd": "printf './a.rs:2:5: error: first\\nb.rs:4:5: error: second\\n'; exit 1",
  "file_regex": "^([^:]+):([0-9]+):([0-9]+):",
  "working_dir": "$folder"
}
EOF

# Wait until a probe field matches a substring, or fail after timeout.
wait_field_contains() {
  local key="$1" needle="$2" label="$3" got=""
  for _ in $(seq 1 60); do
    drive_dump
    got="$(drive_field "$key")"
    if [[ "$got" == *"$needle"* ]]; then
      return 0
    fi
    sleep 0.1
  done
  fail "$label" "$key is '$got', expected substring '$needle' (active_path=$(drive_field active_path) sel=$(drive_field sel) tabs=$(drive_field tabs) input=$(drive_field input))"
}

# Open the project folder and a.rs in the real macOS window.
# drive_launch places extra args before $1, so pass a.rs first and $proj second.
drive_launch "$proj/a.rs" "$proj"
sleep 0.6

# Trigger Cmd+B (keycode 11 = 'b').
drive_key tap 11 cmd
wait_field_contains announcement "with exit code 1]" "cmd_b_runs_sublime_build"
pass "cmd_b_runs_sublime_build"

# Press F4 (keycode 118 = F4) -> jump to error 1 of 2 (./a.rs:2:5).
drive_key tap 118 none
wait_field_contains announcement "Build Error 1 of 2" "f4_first_error"
drive_dump
tabs_after_f4="$(drive_field tabs)"
active_after_f4="$(drive_field active_path)"
sel_after_f4="$(drive_field sel)"
if [[ "$active_after_f4" != *"/a.rs" ]]; then
  fail "f4_first_error_file" "active_path is '$active_after_f4', expected a.rs"
fi
if [[ "$tabs_after_f4" != "1" ]]; then
  fail "f4_no_duplicate_tab" "tabs is '$tabs_after_f4', expected 1 (tab_paths=$(drive_field tab_paths))"
fi
# Line 1 is "fn alpha() {\n" (13 chars); line 2 col 5 is 13 + 4 = 17.
if [[ "$sel_after_f4" != "17:17" ]]; then
  fail "f4_first_error_cursor" "sel is '$sel_after_f4', expected 17:17"
fi
pass "f4_first_error_reuses_tab_and_places_cursor"

# Typing right after F4 must go to the editor buffer, not the terminal dock.
drive_key type "Z"
sleep 0.25
drive_dump
text_after_type="$(drive_field text)"
if [[ "$text_after_type" != *"    Zlet one = 1;"* ]]; then
  fail "f4_focuses_editor" "typed 'Z' did not reach editor (text='$text_after_type')"
fi
pass "f4_focuses_editor_for_immediate_editing"

# Press F4 again -> jump to error 2 of 2 (b.rs:4:5), opening b.rs on worker.
drive_key tap 118 none
wait_field_contains active_path "/b.rs" "f4_second_error_opens_file"
# Line 1: "fn beta() {\n" (12), Line 2: "    let two = 2;\n" (17),
# Line 3: "    let three = 3;\n" (19) => line 4 starts at 48, col 5 => 52.
wait_field_contains sel "52:52" "f4_second_error_cursor"
drive_dump
if [[ "$(drive_field tabs)" != "2" ]]; then
  fail "f4_second_error_tabs" "tabs is '$(drive_field tabs)', expected 2"
fi
pass "f4_second_error_opens_file_and_places_cursor"

# Press Shift+F4 -> jump back to error 1 of 2 (a.rs:2:5).
drive_key tap 118 shift
wait_field_contains announcement "Build Error 1 of 2" "shift_f4_prev_error"
wait_field_contains active_path "/a.rs" "shift_f4_returns_to_a"
pass "shift_f4_steps_back_to_first_error"

echo "ALL C-04 BUILD->F4 CHECKS PASSED" | tee -a "$report"
