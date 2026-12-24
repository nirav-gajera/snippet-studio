# Contributing to Snippet Studio

Thank you for contributing to Snippet Studio. This guide covers local setup, repository conventions, verification checks, and how to submit changes.

## Prerequisites

- **Rust**: `1.99+` (edition `2024`) with `rustfmt`, `clippy`, and the WebAssembly target:
  ```powershell
  rustup target add wasm32-unknown-unknown
  ```
- **wasm-bindgen CLI**: Version `0.2.130` (must match `wasm-bindgen = "=0.2.130"` in `studio-wasm/Cargo.toml`):
  ```powershell
  cargo install wasm-bindgen-cli --version 0.2.130 --locked
  ```
- **Node.js**: `22.18+` / `24.11+` / `26+` (matches `engines.node` in `package.json`). On Windows PowerShell, use `npm.cmd`.
- **Database**: SQLite works out of the box via `.env.example` (`DB_CONNECTION=sqlite`). CI runs Rust tests against PostgreSQL 18.

## Getting started

1. Fork and clone the repository.
2. Copy `.env.example` to `.env` if `.env` does not exist yet.
3. Install dependencies, run migrations, and build both frontend and WASM assets:
   ```powershell
   npm.cmd ci
   cargo run -- migrate
   npm.cmd run build
   npm.cmd run build:studio
   ```
4. Start the local dev environment (`server`, `queue`, and `vite` via `concurrently`):
   ```powershell
   npm.cmd run dev
   ```

> **Note:** `/public/build` is gitignored. Whenever you edit `studio-wasm/src/lib.rs`, run `npm.cmd run build:studio` so `/studio` serves the updated WebAssembly bundle.

## Project layout

- `src/app.rs` — Laravel for Rust application configuration and health route (`/up`)
- `src/routes/` — Web (`web.rs`), API (`api.rs`), and broadcast (`channels.rs`) routes
- `src/http/handlers/` — Request handlers (`welcome.rs`, `studio.rs`)
- `src/studio.rs` — Server-side stateless snippet normalization, formatting, diff, and SVG generation
- `studio-wasm/` — Leptos 0.8 CSR WebAssembly crate compiled to `public/build/studio/`
- `resources/js/` — Inertia + React + TypeScript landing and error pages
- `resources/views/` — HTML entrypoints (`app.html` for Inertia, `studio.html` for WASM Studio)
- `tests/` — Integration tests using `#[laravel::test]`
- `docs/` — Project documentation and screenshots

## Coding and UI conventions

- **UI changes**: Read `design.md` before modifying visual styles, spacing, responsive breakpoints, or interactions.
- **Rust backend**: Follow `AGENTS.md` and the framework skills in `.agents/skills/`. Keep handlers lean and resource-oriented, avoid speculative abstractions, and check installed `laravel-rust` (`0.4`) docs before using framework APIs.
- **Formatting & linting**: Keep Rust formatted with `cargo fmt --all` and TypeScript/CSS clean with `npm.cmd run check:fix`.

## Verification before opening a PR

Run the full CI check suite plus the `studio-wasm` build locally before pushing:

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo check --manifest-path studio-wasm/Cargo.toml --target wasm32-unknown-unknown
npm.cmd run types:check
npm.cmd run check
npm.cmd run build
npm.cmd run build:studio
```

If your changes affect behavior, routes, setup, or tests:
1. Add or update automated tests under `tests/` (or unit tests in the relevant module).
2. Update the affected files under `docs/`, `README.md`, and `CHANGELOG.md` following the mapping in `AGENTS.md`.

## Releases

`.github/workflows/release.yml` automatically builds, tags (`vX.Y.Z`), and creates a GitHub Release on pushes to `main` when both a source file and `CHANGELOG.md` are modified. Keep the latest semantic-version heading (`## [X.Y.Z] - YYYY-MM-DD`) at the top of `CHANGELOG.md`.

## Submitting pull requests

- Keep PRs focused on a single feature, fix, or documentation improvement.
- Describe what changed, why it changed, and which checks/viewports were verified.
- By contributing, you agree that your contributions will be licensed under the MIT License in `LICENSE.md`.

