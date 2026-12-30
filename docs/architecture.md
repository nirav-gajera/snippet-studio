# Architecture

Snippet Studio combines a Laravel for Rust (`0.4`) backend with two frontend surfaces:

1. **Landing page (`/`)** — Rendered by Inertia v3 + React (`src/http/handlers/welcome.rs` -> `resources/js/pages/Welcome.tsx` inside `resources/views/app.html`).
2. **Studio workspace (`/studio`)** — Served as a dedicated HTML shell (`src/http/handlers/studio.rs` -> `resources/views/studio.html`) that mounts the compiled `studio-wasm` Leptos `0.8` CSR WebAssembly application into `#studio-root` via `init({ module_or_path: '/build/studio/snippet_studio_wasm_bg.wasm' })`.

## Client-side Studio (`studio-wasm/src/lib.rs`)

`studio-wasm/src/lib.rs` owns all active `/studio` UI state and browser interactions:

- Reactive Leptos signals for source code, filename, language, active preset, compare mode, left/right card settings, mobile tabs (`Code`, `Preview`, `Style`), formatting preview, and status notices.
- Syntax token coloring and HTML preview rendering inside Rust/WASM.
- Formatting review (`serde_json` pretty-printing for JSON; trailing-whitespace trimming for other languages) with Apply/Cancel controls.
- Browser adapters via `web-sys` limited to `localStorage` draft persistence (`snippet-studio-draft`), `navigator.clipboard` copy, HTML5 `<canvas>` (`CanvasRenderingContext2d`) PNG rendering, and `<a download>` triggers.
- The desktop workspace grid is also controlled by Rust/WASM signals: the source panel width is clamped to `200px`–`480px`, the pointer/keyboard resize separator updates the center workspace continuously, and collapse/expand restores the last expanded width. These preferences are persisted separately as `snippet-studio-layout`; mobile uses the existing Code/Preview/Style tab layout and hides the desktop separator.

## Server-side routes and preview module (`src/`)

- `src/app.rs` — Configures migrations (`database/migrations/`), session auth scaffolding, routing, middleware (`HandleInertiaRequests`), and the `/up` health check.
- `src/routes/web.rs` — Defines `GET /`, `GET /studio`, and `POST /studio/preview`.
- `src/routes/api.rs` — Defines `GET /api/version` returning `{ "laravel": laravel::VERSION }`.
- `src/studio.rs` — Stateless backend preview helper used by `POST /studio/preview`: bounds input (`MAX_SOURCE_BYTES = 120_000`), applies paste cleanup (fences, line numbers, common indentation), formats JSON/SQL/whitespace, generates line diffs, and returns HTML + SVG artwork metadata (`PreviewResponse`).

## Visual separation

The code-card fill color (`#29253b` / `#f1ede6` or custom hex) and outer artwork stage background (`none`, `aurora`, `sunset`, `ocean`, `lavender`, `paper`) are independent settings. Exporting with `none` renders only the card; any gradient background wraps the card in a padded gradient stage.

## SEO boundary

The Inertia shell (`resources/views/app.html`) provides global crawler metadata (`description`, `author`, `theme-color`, `robots`, `canonical`, `favicon.ico`), while `resources/js/pages/Welcome.tsx` supplies landing-page canonical, Open Graph/Twitter, and `WebSite`/`WebApplication` JSON-LD metadata through Inertia `Head`. The standalone Studio shell (`resources/views/studio.html`) includes its own `/studio` canonical, social metadata, and favicon links. Static `public/robots.txt` and `public/sitemap.xml` expose the two public indexable routes.
