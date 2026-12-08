# Spec 181: PaperPilot Obsidian Plugin

## Goal
Provide a 100% local PDF-to-Markdown Note & RAG Chunks plugin inside Obsidian using `paperpilot-wasm` (`paperpilot-js` WASM engine), with zero external server or CLI dependencies.

## Commands
1. **PaperPilot: Convert PDF to Markdown Note** (`paperpilot-convert-pdf-to-markdown`)
   - Reads the active PDF file in the Obsidian vault (or prompts/errors cleanly if no PDF is active).
   - Converts PDF bytes to Markdown with YAML frontmatter (`title`, `source`, `pages`, `converted_at`) and writes a sibling `.md` note in the vault.
   - Opens the newly created Markdown note.
2. **PaperPilot: Extract PDF Metadata / Info** (`paperpilot-extract-pdf-metadata`)
   - Reads the active PDF file in the vault.
   - Extracts metadata (title, author, page count, creation date, etc.) via `paperpilot-wasm` and displays a formatted summary notice / modal.
3. **PaperPilot: Chunk PDF for RAG** (`paperpilot-chunk-pdf-rag`)
   - Reads the active PDF file in the vault.
   - Splits the extracted content into RAG-ready chunks and writes a `.chunks.json` (or `.chunks.md`) file alongside the PDF.

## Packaging
- `manifest.json`: `id: "paperpilot"`, `name: "PaperPilot PDF"`, `version: "0.10.0"`, `minAppVersion: "1.5.0"`, `isDesktopOnly: false`.
- `package.json`: `obsidian`, `esbuild`, `typescript`, `@types/node`, and `paperpilot-wasm` (with clean WASM loader wrapper).
- `tsconfig.json`: Strict TypeScript configuration targeting ES2020/ESNext for Obsidian.
- `esbuild.config.mjs`: Bundles `src/main.ts` into `main.js` (CJS, externalizing `obsidian` and Node/Electron built-ins).
- `src/main.ts`: `PaperPilotPlugin extends Plugin` with command registration, WASM initialization, vault file I/O, and clean error handling.
- `README.md`: Installation (BRAT & Community Plugins submission) and usage instructions.
