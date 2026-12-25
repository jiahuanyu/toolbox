# Repository Guidelines

## Project Structure & Module Organization

Toolbox is a local-first Windows/Linux desktop application built with Rust/GPUI and a Python conversion sidecar.

- `src/main.rs`, `src/app.rs`, and `src/ui.rs`: application startup, screens, and shared controls.
- `src/jobs.rs`, `src/models.rs`, `src/settings.rs`, and `src/storage.rs`: job execution, data types, settings, and persistence. `src/tools.rs` registers tools; `src/utilities.rs` implements local utilities.
- `converter/toolbox_converter/`: JSONL protocol, PDF/image conversion, and document generation; `converter/tests/` contains Python tests.
- `assets/`: UI icons and platform resources. `scripts/`: development and sidecar build helpers. `binaries/`: generated sidecars named by target triple.
- `.github/workflows/`: CI and release workflows.

## Build, Test, and Development Commands

Run commands from the repository root unless noted. Use stable Rust and Python 3.12; see CI for native dependencies.

- `cargo run`: launch the desktop app. On Windows, `scripts/dev-desktop.cmd` loads Visual Studio and repository-local Rust tooling.
- `cargo check`: check compilation; `cargo build --release`: build the optimized application.
- `cargo fmt --all -- --check`: verify Rust formatting; use `cargo fmt --all` to apply it.
- `python -m pip install -r converter/requirements.lock`: install pinned converter/build dependencies, preferably in `converter/.venv`.
- `./scripts/build-sidecar.ps1` (Windows) or `bash ./scripts/build-sidecar.sh` (Linux): download checksum-verified OCR models and package the sidecar with PyInstaller.

## Coding Style & Naming Conventions

Use four-space indentation. Follow Rust 2024 conventions and `rustfmt`: `snake_case` functions/modules, `PascalCase` types, and `SCREAMING_SNAKE_CASE` constants. Python uses `snake_case`, type annotations, and dataclasses; no Python formatter or linter is configured. Preserve existing Chinese UI copy and camelCase JSON protocol fields.

## Testing Guidelines

- Run Rust unit tests with `cargo test --lib`; use descriptive behavior names inside inline `#[cfg(test)]` modules.
- From `converter/`, run `python -m unittest discover -s tests -v`. Name files `test_*.py` and methods `test_*`.
- Enable engine integration tests with `RUN_ENGINE_TESTS=1` and available OCR models. These tests are skipped by default.
- Add regression tests for changed conversion, protocol, or utility behavior. No numeric coverage threshold is configured.

## Commit & Pull Request Guidelines

Follow the existing Conventional Commit style: `feat: add multi-tool tabs` or `refactor: migrate desktop app to GPUI`. Keep commits focused. PRs should describe behavior changes, link relevant issues, report validation commands/results, and include screenshots for UI changes. Note Windows/Linux-specific effects.

## Configuration & Data Handling

Set `TOOLBOX_CONVERTER` to override the sidecar executable. Reserve sidecar stdout for JSONL events; send diagnostics to stderr. Never persist document passwords. Keep generated binaries, OCR models, virtual environments, and build output out of commits.
