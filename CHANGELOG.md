# Changelog

All notable changes to Snippet Studio are documented in this file.

## [0.1.0] - 2026-12-23

### Added

- Public Rust/WASM Snippet Studio workspace with code editing, formatting, previews, presets, comparison, and PNG export.
- `CONTRIBUTING.md` with Rust/WASM (`wasm32-unknown-unknown`, `wasm-bindgen-cli`) and Node setup, project layout, coding/UI conventions, and PR verification checklist.
- `docs/README.md` indexing all project documentation under `docs/`.
- `## Documentation Mapping` and `studio-wasm/` / `build:studio` references in `AGENTS.md` for ongoing doc maintenance.

### Changed

- Updated `README.md` to reflect the active Leptos Rust/WASM client (`studio-wasm/src/lib.rs`) at `/studio`, the stateless `POST /studio/preview` endpoint (`src/studio.rs`), accurate privacy/canvas-export behavior, and WASM build prerequisites.
- Synced `docs/setup.md`, `docs/architecture.md`, `docs/editor-and-export.md`, `docs/library-and-sharing.md`, and `docs/testing.md` with the current implementation and test coverage.
