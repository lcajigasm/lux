# Source after macos-drive.sh. Isolate historical artifacts from target/release
# so the next scenario will still measure the current checkout.
perf_baseline_cleanup() {
  drive_stop
  if [[ -d "$baseline_dir/source" ]]; then
    git worktree remove --force "$baseline_dir/source"
  fi
  rmdir "$baseline_dir"
}

perf_baseline() {
  local revision="$1"
  bash "$root/scripts/stage-lux-app.sh" --release
  git fetch --depth 1 origin "$revision"
  baseline_dir="$(mktemp -d)"
  trap perf_baseline_cleanup EXIT
  git worktree add --detach "$baseline_dir/source" "$revision"
  (
    cd "$baseline_dir/source"
    # Share dependencies between historical comparisons only.
    CARGO_TARGET_DIR="$root/target/perf-baseline" cargo build -p lux --release --locked
    mkdir -p target/release
    cp "$root/target/perf-baseline/release/lux" target/release/lux
    bash scripts/stage-lux-app.sh --release --no-build
  )
}
