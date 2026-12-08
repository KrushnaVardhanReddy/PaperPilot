import { Notice, Plugin, stringifyYaml, TFile } from "obsidian";
import { getPaperPilotWasm, PdfMetadata } from "./wasm";

export default class PaperPilotPlugin extends Plugin {
  async onload(): Promise<void> {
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

  private getActivePdfFile(): TFile | null {
    const file = this.app.workspace.getActiveFile();
    if (!file || file.extension.toLowerCase() !== "pdf") {
      new Notice("PaperPilot: Please open or select a PDF file first.");
      return null;
    }
    return file;
  }

  private async readPdfBytes(file: TFile): Promise<Uint8Array> {
    const buffer = await this.app.vault.readBinary(file);
    return new Uint8Array(buffer);
  }

  private getUnusedOutputPath(basePath: string, suffix: string): string {
    const stem = basePath.replace(/\.pdf$/i, "");
    let candidate = `${stem}${suffix}`;
    let counter = 1;
    while (this.app.vault.getAbstractFileByPath(candidate) !== null) {
      candidate = `${stem} (${counter})${suffix}`;
      counter++;
    }
    return candidate;
  }

  private formatFrontmatter(file: TFile, meta: PdfMetadata): string {
    const frontmatter: Record<string, unknown> = {
      title: meta.title || file.basename,
      source: `[[${file.path}]]`,
      pages: meta.pages ?? 0,
      converted_at: new Date().toISOString()
    };
    if (meta.author) {
      frontmatter.author = String(meta.author);
    }
    return `---\n${stringifyYaml(frontmatter)}---\n`;
  }

  private async handleConvertPdfToMarkdown(): Promise<void> {
    const file = this.getActivePdfFile();
    if (!file) return;

    try {
      new Notice(`PaperPilot: Converting ${file.name}...`);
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
      new Notice(`PaperPilot: Created ${noteFile.name}`);
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      console.error("PaperPilot convert error:", err);
      new Notice(`PaperPilot Error: ${msg}`);
    }
  }

  private async handleExtractMetadata(): Promise<void> {
    const file = this.getActivePdfFile();
    if (!file) return;

    try {
      const wasm = await getPaperPilotWasm();
      const bytes = await this.readPdfBytes(file);
      const meta = await wasm.extractMetadata(bytes);
      const summary = [
        `Title: ${meta.title || file.basename}`,
        `Author: ${meta.author || "Unknown"}`,
        `Pages: ${meta.pages ?? "Unknown"}`
      ].join("\n");
      new Notice(`PaperPilot PDF Info:\n${summary}`, 8000);
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      console.error("PaperPilot metadata error:", err);
      new Notice(`PaperPilot Error: ${msg}`);
    }
  }

  private async handleChunkPdfForRag(): Promise<void> {
    const file = this.getActivePdfFile();
    if (!file) return;

    try {
      new Notice(`PaperPilot: Chunking ${file.name} for RAG...`);
      const wasm = await getPaperPilotWasm();
      const bytes = await this.readPdfBytes(file);
      const chunks = await wasm.chunkPdf(bytes);

      const targetPath = this.getUnusedOutputPath(file.path, ".chunks.json");
      const payload = JSON.stringify(
        {
          source: file.path,
          generatedAt: new Date().toISOString(),
          chunkCount: chunks.length,
          chunks
        },
        null,
        2
      );

      await this.app.vault.create(targetPath, payload);

      new Notice(`PaperPilot: Saved ${chunks.length} RAG chunks to ${targetPath}`);
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      console.error("PaperPilot chunk error:", err);
      new Notice(`PaperPilot Error: ${msg}`);
    }
  }
}
