# Testing

## Automated checks

CI (`.github/workflows/ci.yml`) and local WASM verification use the following commands:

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

## Current automated test coverage

- `tests/welcome.rs` — `GET /` returns HTTP `200`.
- `tests/api.rs` — `GET /api/version` returns HTTP `200` with `{ "laravel": laravel::VERSION }`.
- **Coverage gaps**: `GET /studio`, `POST /studio/preview`, `src/studio.rs` unit tests, and `studio-wasm` browser tests do not currently have automated test cases in `tests/` or `studio-wasm/`.

## Manual browser verification checklist

Before deployment, also verify that `GET /robots.txt` allows crawling and points to `/sitemap.xml`, `GET /sitemap.xml` contains only `/` and `/studio`, and both page heads contain the expected title, description, canonical URL, social metadata, favicon, and (for `/`) valid WebSite/WebApplication JSON-LD.

For a release push that changes source code and `CHANGELOG.md`, verify the generated release body includes a `Contributors` section with clickable GitHub profile avatars. Commits that cannot be linked to a GitHub account should use the name-only fallback.

After running `npm.cmd run build`, `npm.cmd run build:studio`, and `npm.cmd run dev`:

1. Visit `/` and verify navigation to `/studio` works.
2. In `/studio`, edit code, switch languages, and format valid/invalid JSON to verify the **Formatting preview** **Apply** / **Cancel** flow.
3. Switch between **Team Chat** and **Tutorial** presets, toggle **Compare**, and edit **Left card 1** and **Right card 2** independently.
4. Click **Save draft**, reload `/studio`, and verify the draft restores from `localStorage`.
5. Click **Copy code** and verify clipboard behavior, then click **Export PNG** / **Download PNG** at `1×`, `2×`, and `3×` scales with both `none` and gradient artwork backgrounds.
6. Check responsive layout across desktop and mobile (`01 Code`, `02 Preview`, `03 Style` tabs) per `design.md`.
7. At desktop width, drag the Source separator left and right, verify the 200px minimum and 480px maximum, collapse and expand the panel, and confirm its previous width returns without changing source, language, presentation, compare state, or export output. Reload and verify the layout preference restores. At mobile width, verify the separator is absent and the Code/Preview/Style tabs still show the complete controls.
