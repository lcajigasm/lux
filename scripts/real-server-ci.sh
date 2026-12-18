#!/usr/bin/env bash
# The ordinary workspace test skips the language-server fixtures. Also
# fail on an empty test selection, e.g. after a module or test rename.
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"
rust-analyzer --version
rustfmt --version
clangd --version
go version
gopls version

run_tests() {
  local target="$1"
  shift
  local report
  report="$(mktemp)"
  local -a args=(-p lux-lsp --lib)
  if [[ "$target" == desktop ]]; then
    args=(-p lux --bin lux)
  elif [[ "$target" != lib ]]; then
    args=(-p lux-lsp --test "$target")
  fi
  cargo test --locked "${args[@]}" -- --ignored --exact "$@" \
    --test-threads=1 --color never | tee "$report"
  grep -Fq "test result: ok. $# passed; 0 failed;" "$report" || {
    echo "Expected $# passing $target fixtures" >&2
    return 1
  }
  rm -f "$report"
}

run_tests lib \
  sync::real_server::incremental_change_is_reflected_by_the_server \
  diagnostics::real_server::publishes_a_real_error_then_clears_it_once_fixed \
  formatting::real_server::document_formatting_produces_real_rustfmt_output
run_tests multi_server servers::rust_analyzer_works servers::clangd_works
run_tests desktop \
  lsp::real_server_tests::rust_analyzer_drives_diagnostics_and_definition_in_the_app \
  lsp::real_server_tests::rust_analyzer_formats_and_undoes_in_the_app \
  lsp::real_server_tests::clangd_formats_and_undoes_in_the_app \
  lsp::real_server_tests::clangd_navigates_definitions_and_all_references \
  lsp::real_server_tests::clangd_supplies_independent_annotations_without_mutating_the_selection \
  lsp::real_server_tests::clangd_restarts_with_dirty_buffers_and_opens_a_log_snapshot \
  lsp::real_server_tests::gopls_rename_reviews_two_files_and_undoes_in_one_step \
  lsp::real_server_tests::rust_analyzer_rename_reviews_two_files_and_undoes_in_one_step \
  lsp::real_server_tests::clangd_quick_fix_keeps_the_file_unsaved_and_undoable
