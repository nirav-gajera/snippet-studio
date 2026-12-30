# Editor and export

The `/studio` workspace runs in WebAssembly (`studio-wasm/src/lib.rs`) while `src/studio.rs` provides a stateless JSON preview/SVG backend endpoint (`POST /studio/preview`).

## Supported languages and input limits

- **Languages in Studio UI**: `TypeScript`, `TSX`, `JavaScript`, `JSON`, `SQL`, `Rust`, `PHP`, and `Plain text`.
- **Input bounds**: The WASM editor caps textarea input at `30,000` characters (`studio-wasm/src/lib.rs`). The backend `POST /studio/preview` endpoint accepts up to `MAX_SOURCE_BYTES = 120_000` bytes (`src/studio.rs`).

## Formatting and review

- **WASM editor (`rust_format`)**: Pretty-prints valid JSON with `serde_json::to_string_pretty` and trims trailing whitespace per line for all other languages. When changes are produced, a **Formatting preview** panel opens with **Apply** and **Cancel** actions.
- **Backend `/studio/preview` (`format_source`)**: Additionally formats SQL clauses (`SELECT`, `FROM`, `WHERE`, `GROUP BY`, `ORDER BY`, `LIMIT`, joins) and returns a line-oriented `diff` string.

## Presets, compare mode, and styling

- **Presets**:
  - **Team Chat**: `#29253b` card, `aurora` stage, `36px` padding, `15px` font, line numbers off, `2×` scale.
  - **Tutorial**: `#f1ede6` light card, `paper` stage, `52px` padding, `16px` font, line numbers on, `2×` scale.
- **Compare mode**: Displays two `Preview` cards side by side from the same source and lets you target **Left card 1** or **Right card 2** in the inspector.
- **Canvas & Code controls**: Filename, card color picker, artwork background (`none`, `aurora`, `sunset`, `ocean`, `lavender`, `paper`), padding (`20–80px`), output scale (`1×`, `2× Retina`, `3×`), font size (`12–22px`), and line numbers toggle.
- **UI controls currently pending wiring in `studio-wasm`**: The header appearance button, paste-cleanup checkboxes (`Markdown fences`, `Copied line numbers`), and `Fit` / `100%` stage zoom buttons render in the markup without click/change handlers yet.

## Source panel layout

On desktop, the Source panel can be resized with the vertical separator. Pointer dragging and keyboard arrows adjust its width between `200px` and `480px`, with the maximum reduced automatically when the viewport cannot preserve the stage and inspector. The Source heading control collapses the panel into a narrow expand rail; expanding restores the previous width. The grid transition is disabled while dragging to keep typing and preview updates responsive. Layout preferences use the separate `snippet-studio-layout` localStorage key and do not modify the saved snippet draft. At mobile widths, the existing Code/Preview/Style tabs remain the navigation model and desktop resizing is disabled.

## Footer branding

The Presentation inspector includes a single footer-branding group with an icon-only platform selector and an independent text field. The supported platforms are GitHub, LinkedIn, Website, and None. The default is GitHub plus `snippet studio`; selecting None hides only the icon, so custom text remains editable and visible. Empty text is valid and removes the left footer content entirely.

`footerPlatform` and `footerText` are saved in the existing `snippet-studio-draft` localStorage object. Older drafts that do not contain these properties use the defaults, while explicit `none` and empty-string values are restored unchanged. The same values are passed to both live preview cards and the Rust/WASM canvas PNG renderer. The provided `docs/github-icon.png`, `docs/linkedin-icon.png`, `docs/browser-icon.png`, and `docs/none-icon.png` files are embedded as data URLs, so export waits for the selected icon to load before capturing the canvas.

## PNG export

Clicking **Export PNG** or **Download PNG** invokes `export_png` in `studio-wasm/src/lib.rs`, which draws the selected background (card-only for `none` or a 3-stop linear gradient with `72px` outer margin), rounded card shadow, window dots, filename, syntax-colored wrapped lines, and footer onto an offscreen `<canvas>` scaled by `1×`–`3×`, then triggers a `<filename>.png` download.
