# Spec 181: `apps/web` Responsive Card Slider GIF Showcase

## Metadata
- **Spec Number**: 181
- **Title**: `apps/web` Responsive Card Slider GIF Showcase (`GifShowcaseStrip.svelte`)
- **Phase**: Web Landing Page / Developer & Product Showcase
- **Status**: ✅ Completed
- **Impacted Systems**:
  - `apps/web/public/demos/` (10 showcase GIFs: `week01-zero-leak-redaction.gif`, `week02-mcp-agent-bates-split.gif`, `week03-structure-aware-rag.gif`, `week04-document-forensics-diff.gif`, `week07-pdfa-archival.gif`, `week10-office-to-markdown.gif`, `week11-batch-compression-scale.gif`, `week12-agentic-pdf-repair.gif`, `week19-metadata-scrubbing.gif`, `week28-python-pipe-68-tools.gif`)
  - `apps/web/src/components/GifShowcaseStrip.svelte` (Svelte 5 responsive card slider + lightbox modal)
  - `apps/web/src/App.svelte` (landing page integration)

---

## 1. Executive Summary & Goals

Visitors landing on `apps/web` need an immediate, visual demonstration of PaperPilot's core capabilities across privacy, AI/RAG, forensics, compliance, conversion, optimization, repair, and Python/CLI pipelines—without having to run a command or upload a file first.

### Key Objectives:
1. **Static Demo Assets**: Bundle 10 curated showcase GIFs in `apps/web/public/demos/` served directly at `/demos/<filename>.gif`.
2. **Responsive Card Slider (`GifShowcaseStrip.svelte`)**:
   - Horizontal scroll-snap card slider showing 3 cards on desktop, 2 on tablet, and 1 on mobile, with `<` / `>` navigation arrows and bottom dot indicators.
   - Each card includes a lazy-loaded GIF preview (`loading="lazy"`) on top, category badge, title, 2-line clamped description, and **"Try this tool →"** button.
3. **Interactive Lightbox Modal**:
   - Clicking any card's GIF preview opens a centered lightbox modal displaying the enlarged GIF, title, description, and a **"Try this tool →"** action that scrolls smoothly to `#wasm-playground` (and closes the modal).
   - Accessible keyboard and pointer dismissal: `Escape` key, backdrop click, and explicit close button.
4. **Landing Page Integration**: Render `<GifShowcaseStrip />` in `apps/web/src/App.svelte` right below the social-proof strip.

---

## 2. Task Breakdown

- [x] **Task 1**: Copy 10 curated showcase GIFs from `feature/linkedin-showcase-assets:docs/assets/showcase/` into `apps/web/public/demos/`.
- [x] **Task 2**: Implement `apps/web/src/components/GifShowcaseStrip.svelte` as a responsive card slider using Svelte 5 runes (`$state`), `<` / `>` arrows, dot indicators, `loading="lazy"`, card-level "Try this tool →" CTA, and lightbox modal.
- [x] **Task 3**: Wire `GifShowcaseStrip` into `apps/web/src/App.svelte`.
- [x] **Task 4**: Run `npm --prefix apps/web run build` and verify 0 errors.
