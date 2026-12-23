# Library and sharing

Snippet Studio is a public, stateless workspace with no accounts, sign-in routes, server-side snippet storage, or share links.

## Local draft persistence

- Clicking **Save draft** in `/studio` writes the active workspace state to `window.localStorage` under the key `snippet-studio-draft` (`studio-wasm/src/lib.rs`).
- Stored fields: `code`, `title`, `language`, `preset`, `compare`, `compare_side`, `left` settings, and `right` settings.
- On load, `load_draft()` automatically restores any existing `snippet-studio-draft` entry from the same browser profile.
- Drafts never leave the browser and are cleared only when the user clears browser site data.

## Privacy boundaries

- Active editing, highlighting, formatting, and PNG rendering in `/studio` execute locally inside WebAssembly without sending code to the server.
- `POST /studio/preview` (`src/http/handlers/studio.rs`) is stateless and does not persist or log submitted source code.
- There is no URL hash/query sharing mechanism; code is never encoded into URLs.
