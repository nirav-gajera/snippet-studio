# Architecture

The code-card theme and outer artwork background are separate settings. PNG export can include a gradient backdrop or remain card-only with the None background option.

Laravel for Rust serves the public landing page at `/` and the public Studio Inertia page at `/studio` from `src/routes/web.rs`. `resources/js/pages/Welcome.tsx` explains the product and links to Studio. `resources/js/pages/Studio.tsx` owns browser-side source state, formatting review, syntax display, and DOM-based image export; source is not posted during editing.
