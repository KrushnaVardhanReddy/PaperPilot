var __create = Object.create;
var __defProp = Object.defineProperty;
var __getOwnPropDesc = Object.getOwnPropertyDescriptor;
var __getOwnPropNames = Object.getOwnPropertyNames;
var __getProtoOf = Object.getPrototypeOf;
var __hasOwnProp = Object.prototype.hasOwnProperty;
var __export = (target, all) => {
  for (var name in all)
    __defProp(target, name, { get: all[name], enumerable: true });
};
var __copyProps = (to, from, except, desc) => {
  if (from && typeof from === "object" || typeof from === "function") {
    for (let key of __getOwnPropNames(from))
      if (!__hasOwnProp.call(to, key) && key !== except)
        __defProp(to, key, { get: () => from[key], enumerable: !(desc = __getOwnPropDesc(from, key)) || desc.enumerable });
  }
  return to;
};
var __toESM = (mod, isNodeMode, target) => (target = mod != null ? __create(__getProtoOf(mod)) : {}, __copyProps(
  // If the importer is in node compatibility mode or this is not an ESM
  // file that has been converted to a CommonJS file using a Babel-
  // compatible transform (i.e. "__esModule" has not been set), then set
  // "default" to the CommonJS "module.exports" for node compatibility.
  isNodeMode || !mod || !mod.__esModule ? __defProp(target, "default", { value: mod, enumerable: true }) : target,
  mod
));
var __toCommonJS = (mod) => __copyProps(__defProp({}, "__esModule", { value: true }), mod);

// src/main.ts
var main_exports = {};
__export(main_exports, {
  default: () => PaperPilotPlugin
});
module.exports = __toCommonJS(main_exports);
var import_obsidian = require("obsidian");

// src/wasm.ts
var cachedEngine = null;
async function getPaperPilotWasm() {
  if (cachedEngine) {
    return cachedEngine;
  }
  try {
    const mod = await import("paperpilot-wasm");
    if (typeof mod.default === "function") {
      await mod.default();
    } else if (typeof mod.init === "function") {
      await mod.init();
    }
    const engine = typeof mod.WasmPdfEngine === "function" ? new mod.WasmPdfEngine() : null;
    cachedEngine = {
      async pdfToMarkdown(bytes) {
        const fn = mod.pdfToMarkdown ?? mod.pdf_to_markdown;
        if (fn)
          return fn(bytes);
        if (engine)
          return engine.extract_text(bytes);
        throw new Error("paperpilot-wasm does not export pdfToMarkdown or WasmPdfEngine");
      },
      async extractMetadata(bytes) {
        const fn = mod.extractMetadata ?? mod.extract_metadata;
        if (fn)
          return fn(bytes);
        if (engine) {
          const raw = JSON.parse(engine.pdf_info(bytes));
          return {
            ...raw,
            pages: raw.pages ?? raw.page_count ?? 0,
            createdAt: raw.createdAt ?? raw.created_at
          };
        }
        throw new Error("paperpilot-wasm does not export extractMetadata or WasmPdfEngine");
      },
      async chunkPdf(bytes, chunkSize = 1e3) {
        const fn = mod.chunkPdf ?? mod.chunk_pdf;
        if (fn)
          return fn(bytes, chunkSize);
        if (engine) {
          const text = engine.extract_text(bytes);
          const chunks = [];
          for (let i = 0, idx = 0; i < text.length; i += chunkSize, idx++) {
            chunks.push({
              index: idx,
              text: text.slice(i, i + chunkSize)
            });
          }
          return chunks;
        }
        throw new Error("paperpilot-wasm does not export chunkPdf or WasmPdfEngine");
      }
    };
    return cachedEngine;
  } catch (err) {
    const message = err instanceof Error ? err.message : String(err);
    throw new Error(`Failed to initialize paperpilot-wasm: ${message}`);
  }
}

// src/main.ts
var PaperPilotPlugin = class extends import_obsidian.Plugin {
  async onload() {
    this.addCommand({
      id: "paperpilot-convert-pdf-to-markdown",
      name: "PaperPilot: Convert PDF to Markdown Note",
      callback: () => this.handleConvertPdfToMarkdown()
    });
    this.addCommand({
      id: "paperpilot-extract-pdf-metadata",
      name: "PaperPilot: Extract PDF Metadata / Info",
      callback: () => this.handleExtractMetadata()
    });
    this.addCommand({
      id: "paperpilot-chunk-pdf-rag",
      name: "PaperPilot: Chunk PDF for RAG",
      callback: () => this.handleChunkPdfForRag()
    });
  }
  getActivePdfFile() {
    const file = this.app.workspace.getActiveFile();
    if (!file || file.extension.toLowerCase() !== "pdf") {
      new import_obsidian.Notice("PaperPilot: Please open or select a PDF file first.");
      return null;
    }
    return file;
  }
  async readPdfBytes(file) {
    const buffer = await this.app.vault.readBinary(file);
    return new Uint8Array(buffer);
  }
  getUnusedOutputPath(basePath, suffix) {
    const stem = basePath.replace(/\.pdf$/i, "");
    let candidate = `${stem}${suffix}`;
    let counter = 1;
    while (this.app.vault.getAbstractFileByPath(candidate) !== null) {
      candidate = `${stem} (${counter})${suffix}`;
      counter++;
    }
    return candidate;
  }
  formatFrontmatter(file, meta) {
    const frontmatter = {
      title: meta.title || file.basename,
      source: `[[${file.path}]]`,
      pages: meta.pages ?? 0,
      converted_at: (/* @__PURE__ */ new Date()).toISOString()
    };
    if (meta.author) {
      frontmatter.author = String(meta.author);
    }
    return `---
${(0, import_obsidian.stringifyYaml)(frontmatter)}---
`;
  }
  async handleConvertPdfToMarkdown() {
    const file = this.getActivePdfFile();
    if (!file)
      return;
    try {
      new import_obsidian.Notice(`PaperPilot: Converting ${file.name}...`);
      const wasm = await getPaperPilotWasm();
      const bytes = await this.readPdfBytes(file);
      const [markdown, metadata] = await Promise.all([
        wasm.pdfToMarkdown(bytes),
        wasm.extractMetadata(bytes).catch(() => ({ pages: 0 }))
      ]);
      const targetPath = this.getUnusedOutputPath(file.path, ".md");
      const content = `${this.formatFrontmatter(file, metadata)}${markdown}`;
      const noteFile = await this.app.vault.create(targetPath, content);
      await this.app.workspace.getLeaf(false).openFile(noteFile);
      new import_obsidian.Notice(`PaperPilot: Created ${noteFile.name}`);
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      console.error("PaperPilot convert error:", err);
      new import_obsidian.Notice(`PaperPilot Error: ${msg}`);
    }
  }
  async handleExtractMetadata() {
    const file = this.getActivePdfFile();
    if (!file)
      return;
    try {
      const wasm = await getPaperPilotWasm();
      const bytes = await this.readPdfBytes(file);
      const meta = await wasm.extractMetadata(bytes);
      const summary = [
        `Title: ${meta.title || file.basename}`,
        `Author: ${meta.author || "Unknown"}`,
        `Pages: ${meta.pages ?? "Unknown"}`
      ].join("\n");
      new import_obsidian.Notice(`PaperPilot PDF Info:
${summary}`, 8e3);
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      console.error("PaperPilot metadata error:", err);
      new import_obsidian.Notice(`PaperPilot Error: ${msg}`);
    }
  }
  async handleChunkPdfForRag() {
    const file = this.getActivePdfFile();
    if (!file)
      return;
    try {
      new import_obsidian.Notice(`PaperPilot: Chunking ${file.name} for RAG...`);
      const wasm = await getPaperPilotWasm();
      const bytes = await this.readPdfBytes(file);
      const chunks = await wasm.chunkPdf(bytes);
      const targetPath = this.getUnusedOutputPath(file.path, ".chunks.json");
      const payload = JSON.stringify(
        {
          source: file.path,
          generatedAt: (/* @__PURE__ */ new Date()).toISOString(),
          chunkCount: chunks.length,
          chunks
        },
        null,
        2
      );
      await this.app.vault.create(targetPath, payload);
      new import_obsidian.Notice(`PaperPilot: Saved ${chunks.length} RAG chunks to ${targetPath}`);
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      console.error("PaperPilot chunk error:", err);
      new import_obsidian.Notice(`PaperPilot Error: ${msg}`);
    }
  }
};
