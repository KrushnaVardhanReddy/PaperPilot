# PaperPilot PDF for Obsidian

100% local PDF → Markdown Note & RAG Chunks inside Obsidian using `paperpilot-wasm` (no external server or CLI required).

## Features
- **PaperPilot: Convert PDF to Markdown Note**: Converts the active vault PDF into a sibling `.md` note with YAML frontmatter (`title`, `source`, `pages`, `converted_at`, `author`).
- **PaperPilot: Extract PDF Metadata / Info**: Extracts and displays PDF metadata (title, author, page count) locally.
- **PaperPilot: Chunk PDF for RAG**: Splits the active PDF into RAG-ready chunks and writes a `.chunks.json` file alongside the PDF.

## Installation

### Manual Local Install (Recommended)
1. Copy `manifest.json` and `main.js` from `packages/obsidian-paperpilot/` into `<your-vault>/.obsidian/plugins/paperpilot/`.
2. Open Obsidian → **Settings → Community plugins → Turn on community plugins**.
3. Enable **PaperPilot PDF**.
4. Open any `.pdf` in your vault, press `Ctrl/Cmd + P`, and run **`PaperPilot: Convert PDF to Markdown Note`** (or **`Extract PDF Metadata / Info`** / **`Chunk PDF for RAG`**).

## Development
```bash
npm install
npm run typecheck
npm run build
```
