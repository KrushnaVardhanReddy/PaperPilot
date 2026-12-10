# Spec 181: `apps/web` Interactive 4-Card GIF Showcase Strip

## Metadata
- **Spec Number**: 181
- **Title**: `apps/web` Interactive 4-Card GIF Showcase Strip (`GifShowcaseStrip.svelte`)
- **Phase**: Web Landing Page / Developer & Product Showcase
- **Status**: ✅ Completed
- **Impacted Systems**:
  - `apps/web/public/demos/` (`week01-zero-leak-redaction.gif`, `week02-mcp-agent-bates-split.gif`, `week12-agentic-pdf-repair.gif`, `week28-python-pipe-68-tools.gif`)
  - `apps/web/src/components/GifShowcaseStrip.svelte` (new Svelte 5 component)
  - `apps/web/src/App.svelte` (landing page integration)

---

## 1. Executive Summary & Goals

Visitors landing on `apps/web` need an immediate, visual demonstration of PaperPilot's core capabilities—zero-leak client-side redaction, MCP agent Bates splitting, self-healing PDF repair, and Python/CLI 68-tool pipelines—without having to run a command or upload a file first.

### Key Objectives:
1. **Static Demo Assets**: Bundle 4 curated showcase GIFs in `apps/web/public/demos/` served directly at `/demos/<filename>.gif`.
2. **4-Card Dark Rounded Strip (`GifShowcaseStrip.svelte`)**:
   - Responsive 4-column grid (collapsing cleanly on tablet/mobile) with dark rounded cards (`#0f172a` / `#1e293b` surface, subtle border, hover elevation).
   - Lazy-loaded GIFs (`loading="lazy"`) with category badge, concise title, and short description.
3. **Interactive Lightbox Modal**:
   - Clicking any card opens a full-screen/centered lightbox modal displaying the enlarged GIF, title, description, and a **"Try this tool →"** action that scrolls smoothly to `#wasm-playground` (and closes the modal).
   - Accessible keyboard and pointer dismissal: `Escape` key, backdrop click, and explicit close button.
4. **Landing Page Integration**: Render `<GifShowcaseStrip />` in `apps/web/src/App.svelte` right below the social-proof strip.

---

## 2. Task Breakdown

- [x] **Task 1**: Copy the 4 hero GIFs from `feature/linkedin-showcase-assets:docs/assets/showcase/` into `apps/web/public/demos/`.
- [x] **Task 2**: Implement `apps/web/src/components/GifShowcaseStrip.svelte` using Svelte 5 runes (`$state`), `loading="lazy"`, lightbox modal, `Escape`/backdrop close, and "Try this tool →" action.
- [x] **Task 3**: Wire `GifShowcaseStrip` into `apps/web/src/App.svelte`.
- [x] **Task 4**: Run `npm --prefix apps/web run build` and verify 0 errors.
