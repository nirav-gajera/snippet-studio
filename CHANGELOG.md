# Changelog

All notable changes to Snippet Studio are documented in this file.

## [0.1.5] - 2026-12-28

### Added

- Added Google Search Console verification metadata to the public landing page and Studio shell.

## [0.1.4] - 2026-12-24

### Changed

- Release contributor notes now resolve GitHub profiles and render clickable contributor avatars, with a name-only fallback for unlinked commits.

## [0.1.3] - 2026-12-24

### Added

- Release notes now include unique contributor names detected from the commits included in each release push.

## [0.1.2] - 2026-12-24

### Added

- SEO metadata for the public landing page (`resources/views/app.html`, `resources/js/pages/Welcome.tsx`) and Rust/WASM Studio (`resources/views/studio.html`), including canonical URLs, `robots` directives, `theme-color`, `author`, Open Graph/Twitter cards, and `WebSite`/`WebApplication` JSON-LD structured data.
- Public `public/robots.txt` (`Allow: /`, `Sitemap`) and `public/sitemap.xml` covering `/` and `/studio`.

### Changed

- Updated `README.md`, `CONTRIBUTING.md`, `AGENTS.md`, `docs/setup.md`, `docs/architecture.md`, and `docs/testing.md` for SEO/indexing routes, `.github/workflows/release.yml` release rules, and `wasm-bindgen` `0.2.130`.

### Fixed

- Updated favicon `<link>` tags in `resources/views/app.html` and `resources/views/studio.html` to `image/x-icon` with `alternate icon` fallback.

## [0.1.1] - 2026-12-24

### Changed

- Upgraded `wasm-bindgen` to `0.2.130` (`studio-wasm/Cargo.toml`, `.github/workflows/release.yml`) and updated `resources/views/studio.html` to initialize WASM with `init({ module_or_path })`.
- Expanded the landing-page `rustSample` snippet and default Studio starter source (`resources/js/pages/Welcome.tsx`, `src/studio.rs`, `studio-wasm/src/lib.rs`).

### Fixed

- Resolved CI lint and formatting issues in `resources/js/pages/Welcome.tsx` and `.github/workflows/release.yml`.

## [0.1.0] - 2026-12-23

### Added

- Public Rust/WASM Snippet Studio workspace with code editing, formatting, previews, presets, comparison, and PNG export.
- `CONTRIBUTING.md` with Rust/WASM (`wasm32-unknown-unknown`, `wasm-bindgen-cli`) and Node setup, project layout, coding/UI conventions, and PR verification checklist.
- `docs/README.md` indexing all project documentation under `docs/`.
- `## Documentation Mapping` and `studio-wasm/` / `build:studio` references in `AGENTS.md` for ongoing doc maintenance.

### Changed

- Updated `README.md` to reflect the active Leptos Rust/WASM client (`studio-wasm/src/lib.rs`) at `/studio`, the stateless `POST /studio/preview` endpoint (`src/studio.rs`), accurate privacy/canvas-export behavior, and WASM build prerequisites.
- Synced `docs/setup.md`, `docs/architecture.md`, `docs/editor-and-export.md`, `docs/library-and-sharing.md`, and `docs/testing.md` with the current implementation and test coverage.
