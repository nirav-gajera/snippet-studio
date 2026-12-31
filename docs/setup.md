# Setup

## Prerequisites

- **Rust**: `1.99+` (edition `2024`) with `rustfmt`, `clippy`, and the WebAssembly target (`rustup target add wasm32-unknown-unknown`).
- **wasm-bindgen CLI**: `0.2.130`, matching `studio-wasm/Cargo.toml` (`cargo install wasm-bindgen-cli --version 0.2.130 --locked`).
- **Node.js**: `22.18+`, `24.11+`, or `26+` (`package.json`). Use `npm.cmd` in Windows PowerShell if `npm` script execution is restricted.
- **Laravel CLI** (optional): `0.5+`; if unavailable, substitute `cargo run -- <command>`.

## Environment

`.env.example` configures SQLite by default:

```env
DB_CONNECTION=sqlite
DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc
```

Copy `.env.example` to `.env` if `.env` does not exist yet. No user account or auth setup is required for `/studio`.

## Build and run locally

`/public/build` is gitignored, so both the Vite frontend bundle and the `studio-wasm` WebAssembly bundle must be built before visiting `/studio`:

```powershell
npm.cmd ci
cargo run -- migrate   # or: laravel migrate
npm.cmd run build
npm.cmd run build:studio
npm.cmd run dev
```

`npm.cmd run dev` starts the Rust web server (`cargo run`), queue worker (`cargo run --quiet -- queue:work`), and Vite (`vp dev`) concurrently. Open `/` for the landing page or `/studio` for the workspace.

Whenever `studio-wasm/src/lib.rs` changes, re-run `npm.cmd run build:studio` to regenerate `public/build/studio/snippet_studio_wasm.js` and `public/build/studio/snippet_studio_wasm_bg.wasm`.

The Studio WASM crate enables `web-sys` pointer and keyboard event bindings for the desktop Source-panel resize separator. No additional browser package or server service is required; the resize preference is kept in the browser under the `snippet-studio-layout` localStorage key.
