# Snippet Studio

Snippet Studio is an open-source Laravel for Rust workspace for turning source code into presentation-ready PNG images. The public landing page (`/`) uses Inertia and React, while the workspace (`/studio`) runs as a Leptos Rust/WASM client (`studio-wasm`).

## Features

- **In-browser Rust/WASM Studio**: Reactive Leptos 0.8 client compiled to WebAssembly (`studio-wasm/src/lib.rs`) with zero account or sign-in requirements.
- **Syntax & formatting**: Supports Rust, TypeScript, TSX, JavaScript, JSON, SQL, PHP, and plain text. Pretty-prints JSON via `serde_json` and normalizes trailing whitespace for other languages, with an Apply/Cancel formatting review.
- **Compare & presets**: Switch between **Team Chat** and **Tutorial** presets or compare two card styles side by side on the same snippet.
- **PNG export**: Renders the preview card directly on an HTML5 `<canvas>` at 1×, 2×, or 3× scale with optional gradient backdrops (`Aurora`, `Sunset`, `Ocean`, `Lavender`, `Paper`, or `None` for card-only export), including the selected real footer branding icon.
- **Local draft persistence**: Saves drafts privately in `window.localStorage` (`snippet-studio-draft`).
- **Flexible source panel**: On desktop, drag the source-panel divider between 200px and 480px, use the heading control to collapse it, and restore the last expanded width. The layout preference is stored separately in `snippet-studio-layout`.

## Routes

- `GET /` — Public landing page rendered via Inertia/React (`resources/js/pages/Welcome.tsx`)
- `GET /studio` — Public Leptos Rust/WASM workspace (`resources/views/studio.html`)
- `POST /studio/preview` — Stateless Rust JSON preview, formatting, diff, and SVG endpoint (`src/http/handlers/studio.rs`, `src/studio.rs`)
- `GET /robots.txt` — Crawler policy with the public sitemap location
- `GET /sitemap.xml` — Sitemap for the public landing page and Studio workspace
- `GET /api/version` — Returns the active `laravel-rust` version JSON
- `GET /up` — Framework health check

## Quick start

Prerequisites: Rust `1.99+` with the `wasm32-unknown-unknown` target, `wasm-bindgen-cli` (`0.2.130` matching `studio-wasm/Cargo.toml`), Node `22+`/`24+`, and optionally the `laravel` CLI.

The repository targets `laravel-rust 0.4` with SQLite enabled by default (`DB_CONNECTION=sqlite`, `DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc` in `.env.example`). PowerShell may block the `npm` shim on Windows; use `npm.cmd`.

```powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
npm.cmd ci
cargo run -- migrate   # or: laravel migrate
npm.cmd run build
npm.cmd run build:studio
npm.cmd run dev
```

Open `http://localhost:8000` for `/` or `http://localhost:8000/studio` for the workspace.

## Verification checks

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
npm.cmd run types:check
npm.cmd run check
npm.cmd run build
npm.cmd run build:studio
```

## Screenshots

![Welcome](docs/welcome.png)
![Studio](docs/studio.png)

## Architecture & privacy

- `src/studio.rs` and `src/http/handlers/studio.rs` implement the stateless `/studio/preview` JSON endpoint (input bounds up to 120 KB, paste cleanup, JSON/SQL/whitespace formatting, diff, and SVG export).
- `studio-wasm/src/lib.rs` implements the `/studio` browser UI in Leptos 0.8 (up to 30,000 characters in the editor, syntax token highlighting, presets, compare mode, customizable footer branding, resizable/collapsible source panel, separate layout preference persistence, `localStorage` draft saving, clipboard copy, and `<canvas>` PNG download). Footer icon PNG assets live in `docs/` and are embedded into the WASM bundle.
- Because `/studio` executes in WebAssembly inside the user's browser, code entered in the Studio UI stays local to the browser unless explicitly posted to `/studio/preview`. Neither route stores or logs snippets server-side, and there are no account, login, or public sharing flows.

## Search optimization

- The landing page (`resources/views/app.html`, `resources/js/pages/Welcome.tsx`) and `/studio` (`resources/views/studio.html`) define page titles, descriptions, canonical URLs, `robots` directives, `theme-color`, author metadata, Open Graph/Twitter tags, and `WebSite`/`WebApplication` JSON-LD structured data on `/`.
- `public/robots.txt` permits crawling (`Allow: /`) and points crawlers to `public/sitemap.xml`, which lists the public `/` and `/studio` routes.
- The deployed canonical origin is `https://snippetstudio.onrender.com`; update the canonical and sitemap URLs together if the production domain changes.

## Documentation & contributing

- [Documentation index](docs/README.md) — [Setup](docs/setup.md), [Architecture](docs/architecture.md), [Editor and export](docs/editor-and-export.md), [Library and sharing](docs/library-and-sharing.md), and [Testing](docs/testing.md)
- [Contributing guide](CONTRIBUTING.md) — Setup, coding conventions, WASM build notes, and PR checklist
- [Changelog](CHANGELOG.md) — Dated summary of repository changes
- [Design specification](design.md) — Visual tokens, responsive layouts, and UI acceptance gates
- [License](LICENSE.md) — MIT License
