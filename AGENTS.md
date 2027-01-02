# AGENTS.md — Workspace Rules

Rules for any AI agent (or human) working in this repository. These rules
override generic defaults when they conflict.

## Mandatory workflow rules

1. **Commit with changes.** Every coherent change set must be committed to the
   local git repo before ending the turn — never leave work uncommitted.
   Use clear, imperative commit messages (`feat:`, `fix:`, `chore:`, `docs:`).
2. **Update the Handoff.** Every commit that changes project state must also
   update `Handoff.md` (current state, decisions, next steps) in the **same**
   commit. The Handoff is the single source of truth for "where are we".
3. **Do not build or install.** Never run `cargo build`, `cargo install`, or
   add toolchains here. The user builds in a separate sandbox. Static review
   and API verification against docs.rs is the verification method here.
4. **Do not commit `rust.exe`.** It is a 34 MB platform binary, intentionally
   gitignored. Never force-add it.
5. **Version discipline.** Bump `version` in `Cargo.toml` and add a
   `CHANGELOG.md` entry for every user-visible change; tag releases (`vX.Y.Z`)
   when the user approves.

## Project context

- Target CLI: `rust.exe` — **rustingstrata** (Windows x86_64), a
  llama.cpp-style GGUF inference engine. Subcommands: `chat`, `serve`,
  `generate`, `info`, `bench`, `perplexity`, `calibrate`, …
  The GUI is **version-agnostic** (decision 2026-12-18): it never gates on or
  judges the engine version, it just displays whatever `rust.exe --version`
  reports. Do not re-introduce a pinned target version.
- GUI stack (decided): **egui/eframe 0.38**, `rfd` 0.18, `sysinfo` 0.40,
  `ureq` 3, serde/serde_json, crossbeam-channel, regex, dirs.
  Requires Rust **1.95+**, edition 2024.
- eframe 0.38 API notes: `App` trait uses `logic(&mut self, ctx, frame)` for
  non-painting work and `ui(&mut self, ui: &mut Ui, frame)` for rendering;
  the app creator returns `Ok(Box::new(...))`.
- Argument surface lives in `src/cli_spec.rs` — transcribed from
  `rust.exe serve --help` of 1.9.8 (the newest release verified; `chat --help`
  cross-checked too). If the CLI version changes, re-check `--help` output and
  update the spec + telemetry parsers together.
- Telemetry parsers target the log formats verified in 1.8.5 (`prefill N tok/s`,
  `decode N tok/s`, `N tok/s | tg|gen`, `N MB of VRAM free`,
  `N MB of RAM reserved`) plus `serve` endpoints `/metrics` and `/v1/vram`
  (schemas not yet confirmed). Unparseable tok/s lines show a dashboard
  warning instead of failing — treat that warning as the signal to re-verify
  formats against the newer engine release.

## Verification checklist before committing

- [ ] Code changes compile-clean by inspection (no build allowed here)
- [ ] New/changed CLI options reflected in `cli_spec.rs`
- [ ] `CHANGELOG.md` updated under `[Unreleased]` or the new version
- [ ] `Handoff.md` updated
- [ ] `git status` clean after `git add -A && git commit`
