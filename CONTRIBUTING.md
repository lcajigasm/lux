# Contributing

See `CLAUDE.md` for the ten rules. Conventional Commits, English, one
coherent change per PR. `main` always builds.

Before every push, run:

```
./scripts/pre-push.sh
```

That is `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`. Do not push when it is red. CI also runs `./scripts/check-limits.sh`.

Do not implement items in `docs/NON-GOALS.md`.

## Merging

A pull request merges when the required checks in the ruleset on `main`
are green. Nobody has to approve it. Queue the squash merge and GitHub
merges it when they pass:

```
gh pr merge --squash --auto
```

A pull request titled `chore: release X` publishes version X when it
merges (`.github/workflows/release-pr.yml`).

A merge made with `GITHUB_TOKEN` does not start `push` workflows on
`main`.

## Documentation

Living developer docs stay in **English**. User-facing guides live under
`docs/guide/{en,es}` (bilingual EN+ES is the allowed product-locale
exception). Never rewrite ADRs (`docs/adr/`) or receipts (`docs/receipts/`);
supersede ADRs with a new file when a decision changes.
`docs/STATUS.md` is the source of truth for what works. The public website
is built from `site/`.

## Screenshots

The website and the README show the editor only as PNGs from
`scripts/screenshots.sh`. `.github/workflows/screenshots.yml` runs that
script on `workflow_dispatch` and when a GitHub Release is published, on
the standard `macos-15` runner. It builds `lux`, opens
`docs/screenshots/example.rs`, and captures the live window. Do not add
mockups, renders, or SVG drawings of the UI. A Linux checkout can run the
same script under Xvfb when `xvfb-run` and ImageMagick are installed.
