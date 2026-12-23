# Snippet Studio design specification

Snippet Studio is a web workspace for formatting, saving, and presenting code. Its visual identity is a warm editorial studio with a vivid violet accent and a dark working canvas. The signature interaction is comparing multiple presentations of the same snippet on a single stage. Build an original interface using Ray.so as a reference for the speed and convenience of code image export.

## Visual system

| Role | Light | Dark |
| --- | --- | --- |
| Page | #F6F4F0 | #101014 |
| Surface | #FFFFFF | #19191F |
| Text | #1B1A23 | #F5F2FF |
| Secondary text | #605D6D | #B9B5C6 |
| Border | #DEDCE5 | #383641 |
| Primary action | #5935CF | #BEAAFF |
| Text on primary | #FFFFFF | #21133F |
| Editor stage | #14131B | #0D0C12 |

Use Geist or the existing system sans for UI and a local monospace font for code. Use a 64–80px homepage headline at wide widths, 40–46px on phones, 24–28px app headings, and 14–16px UI text. Use 48px primary controls on public pages and 36–44px controls in the workspace. Use an 8px spacing rhythm, 10–14px controls and panels, and a 24px radius for large showcase surfaces. Reserve gradients for export backgrounds and use restrained shadows on floating artwork. Use one icon family with labels for unfamiliar actions. Verify contrast and keyboard focus in both themes. Light, Dark, and System appearance affects the interface independently of the image theme.

## Public homepage

Use a 1240px content width, 32px desktop gutters, and 20px mobile gutters.

- **Header.** Brand at left, Studio and Templates in the middle, Sign in and Open Studio at right. Signed-in users can reach their Library. Give phones one primary action and an accessible menu for secondary links.
- **Hero.** Use a 40/60 split. Left headline reads “Make your code worth sharing.” Follow with “Format a snippet, style it for the right audience, and export it as code or an image.” Primary action is Open Studio. Secondary action scrolls to the template sampler.
- **Hero visual.** Create a dark stage with two overlapping artwork cards built from the real preview component. Use an illustrative booking query or short Laravel-style snippet with fictional data. The front card shows the highlighted code and filename. A row of three actual template buttons changes the large preview. Show the chosen template visibly and announce the change. On phones, use one legible card and keep the buttons reachable.
- **Feature story.** Use two wide compositions instead of a repeated icon grid. First show a messy paste and its formatted result with a line diff. Next show one snippet as Team Chat, Tutorial, and Before & After. Give each example a real action that opens Studio with safe sample data. Finish with a small Library preview showing how a developer can reopen a saved snippet, then one final Open Studio action.
- Use real product visuals and tested features. Keep the public sample distinct from the user's private workspace.

## Studio workspace

At 1440px, use a 64px top bar with filename, save status, theme switch, and a prominent Export button. Below it, start with a 330–380px source panel, flexible center stage, and 264–288px inspector. The source and inspector scroll independently when needed. The stage should have enough width for a useful artwork preview. Give the source panel vertical space and provide an explicit way to collapse the inspector.

| Region | Visible controls and behavior |
| --- | --- |
| Source | Editable code, title, language, Format, and cleanup options. Show format failures beside the editor. Provide an accessible plaintext editing fallback for unsupported languages. |
| Stage | A dark work area with a subtle grid, centered artwork, Fit and 100% controls, and a visible canvas size. Zoom changes the viewport only. The export uses the selected output dimensions. |
| Inspector | Preset selection at top, then sections for Canvas, Code, and Highlights. Show background, padding, font size, line numbers, and output scale with immediate preview updates. |
| Template drawer | A row of thumbnails labeled Team Chat, Tutorial, and Before & After, rendered from the current snippet. A thumbnail switches the preset. Applying a preset leaves the source untouched. |
| Export panel | Show output type, pixel dimensions, filename, and a summary of the selected preset. Make Download PNG prominent. Offer Copy image where supported, and Copy code and Download source as separate actions. Report completion only after the operation succeeds. |

### Signature interactions

- **Compare templates.** Add single-view and compare controls above the stage. Compare displays two different presets using the same current source. The user can change either preset and export either result. On narrow screens, let them switch between the two with clear labels.
- **Select lines.** Let users highlight lines by clicking the preview gutter when line numbers are visible. Also provide a keyboard-accessible line-range field in Highlights. Show the applied ranges and allow clearing them. For a Before & After image, render explicit original and revised text with visible added and removed lines.
- **Format preview.** Show a readable original/updated diff before applying formatting. Provide Apply, Cancel, and Undo. Keep preview and export controls usable if formatting fails.
- **Presets.** Team Chat uses compact padding and minimal chrome. Tutorial shows a filename, line numbers, and optional caption. Before & After shows paired panels or a stacked comparison when output width is limited. When there is no second version, explain how to add one and disable that export.

### Responsive workspace

At 1024px, keep source and stage as the two main panels and move the inspector into a sheet. At 768px and below, switch between Code, Preview, and Style through a labeled tab strip. Keep Export reachable in a sticky bottom action area that respects safe-area spacing. Keep the snippet, styling, selections, and focus behavior consistent when changing tabs. Long code can scroll inside the editor without creating page-wide overflow.

## Library and account pages

Use an account workspace with search, tag filters, and a grid/list switch. Cards show title, language, tags, and last edited date. Show an optional small artwork preview built from a saved preset. Keep Open, Rename, and Delete reachable by keyboard. Add an empty state that opens Studio. Put revision history within the snippet detail UI. Display what changed and allow restoring an older revision as a new revision.

Sign in and registration use a purpose-built split layout at desktop widths. Use a 400–420px form column and a branded dark visual panel with a working-looking sample artwork composition. On mobile, prioritize the form. Keep persistent labels, real field validation, password visibility controls, and working recovery links where supported. Match the homepage typography and action colors.

## Motion and interaction states

Use 120–200ms transitions for drawers, switches, and panel changes. Keep typing, format feedback, and preview updates responsive. Respect reduced-motion preferences. Provide distinct states for empty code, loading syntax assets, formatting errors, export progress and failures, unsaved changes, permission failures, and signed-out Save. Announce status changes accessibly and restore focus after dialogs close.

## Visual acceptance checks

- Render the homepage, Studio, and account screens at 1440×900, 768×1024, and 390×844. Verify 375px overflow, Light and Dark modes, and System preference behavior.
- At 1440px the homepage shows both the headline and a readable product preview in the first viewport. Studio shows source, stage, and inspector together with no overlap. At 390px the Code/Preview/Style controls and Export stay reachable.
- Compare two presets, highlight a range, format and undo, and export one of the two previews. Inspect a downloaded PNG and check dimensions, line numbers, padding, background, and code wrapping against the on-screen artwork.
- Check keyboard traversal, dialog focus, image-copy fallback, and actual sign-in and save states. Record which routes, viewports, themes, and features were verified.
