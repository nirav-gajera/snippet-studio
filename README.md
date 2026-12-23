# Snippet Studio

Snippet Studio is a public Laravel for Rust + Inertia React workspace for turning source code into presentation-ready images. Read [`design.md`](design.md) before changing UI.

## Setup

The repository targets `laravel-rust 0.4` with SQLite enabled. Copy `.env.example` to `.env` if needed; the local defaults use `DB_CONNECTION=sqlite` and `DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc`.

```powershell
npm.cmd ci
laravel migrate
npm.cmd run dev
```

PowerShell may block the `npm` shim; use `npm.cmd`. Useful checks are `cargo test`, `cargo clippy --all-targets`, `npm.cmd run types:check`, `npm.cmd run check`, and `npm.cmd run build`.

## Routes

- `/` - public landing page explaining paste, format, style, compare, and export
- `/studio` - public guest workspace; no sign-in or account is required
- `/up` - framework health check

## Editor and export

The editor starts with a Rust sample and accepts Rust, TypeScript, JavaScript, JSON, SQL, PHP, and plain text. Formatting opens a browser-side review with Apply and Cancel. Preview uses escaped text with lightweight highlighting. Team Chat and Tutorial presets share the same source and can be compared side by side.

PNG export renders the complete preview card—including its header, window dots, filename, padding, line numbers, code colors, footer, and theme—at the selected scale. Choose an Aurora, Sunset, Ocean, Lavender, or Paper artwork background to export the card inside a gradient canvas, or choose None to export only the card.

## Screenshots

![Welcome](./docs/welcome.png)
![Studio](./docs/studio.png)

## Privacy

Guest source is processed in the browser and is not sent to the server by Studio. Save draft stores a draft in browser `localStorage`. There are no account, sign-in, registration, library, or sharing flows in the public product.

## Documentation

Product decisions and validation notes belong in `docs/`: `setup.md`, `architecture.md`, `editor-and-export.md`, `library-and-sharing.md`, and `testing.md`.
