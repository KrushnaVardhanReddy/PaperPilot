# PaperPilot PDF for Obsidian

100% local PDF → Markdown Note & RAG Chunks inside Obsidian using `paperpilot-wasm` (no external server or CLI required).

## Features
- **PaperPilot: Convert PDF to Markdown Note**: Converts the active vault PDF into a sibling `.md` note with YAML frontmatter (`title`, `source`, `pages`, `converted_at`, `author`).
- **PaperPilot: Extract PDF Metadata / Info**: Extracts and displays PDF metadata (title, author, page count) locally.
- **PaperPilot: Chunk PDF for RAG**: Splits the active PDF into RAG-ready chunks and writes a `.chunks.json` file alongside the PDF.

## Installation

### Via BRAT (Beta)
1. Install the **BRAT** plugin from Obsidian Community Plugins.
2. Open BRAT settings → **Add Beta plugin**.
3. Enter this repository URL and select `0.10.0` (or latest).
4. Enable **PaperPilot PDF** in **Settings → Community plugins**.

### Community Plugins Submission
1. Ensure a committed `manifest.json` exists at the repository root of the published plugin repository (Obsidian's submission check requires `manifest.json` at the repo root, not only inside `packages/obsidian-paperpilot/`).
2. Ensure `manifest.json`, `main.js`, and `styles.css` (if any) are attached to a GitHub Release matching `version` (`0.10.0`).
3. Submit a PR to `obsidianmd/obsidian-releases` adding `paperpilot` to `community-plugins.json`.

## Development
```bash
npm install
npm run typecheck
npm run build
```
