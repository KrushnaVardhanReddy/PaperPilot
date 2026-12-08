export interface PdfMetadata {
  title?: string;
  author?: string;
  pages: number;
  createdAt?: string;
  [key: string]: unknown;
}

export interface RagChunk {
  index: number;
  page?: number;
  text: string;
  tokenCount?: number;
}

export interface PaperPilotWasmEngine {
  pdfToMarkdown(bytes: Uint8Array): Promise<string>;
  extractMetadata(bytes: Uint8Array): Promise<PdfMetadata>;
  chunkPdf(bytes: Uint8Array, chunkSize?: number): Promise<RagChunk[]>;
}

let cachedEngine: PaperPilotWasmEngine | null = null;

/**
 * Lazily loads and initializes the local `paperpilot-wasm` module.
 */
export async function getPaperPilotWasm(): Promise<PaperPilotWasmEngine> {
  if (cachedEngine) {
    return cachedEngine;
  }

  try {
    const mod = (await import("paperpilot-wasm")) as unknown as {
      default?: () => Promise<void>;
      init?: () => Promise<void>;
      pdf_to_markdown?: (bytes: Uint8Array) => string;
      pdfToMarkdown?: (bytes: Uint8Array) => string;
      extract_metadata?: (bytes: Uint8Array) => PdfMetadata;
      extractMetadata?: (bytes: Uint8Array) => PdfMetadata;
      chunk_pdf?: (bytes: Uint8Array, chunkSize?: number) => RagChunk[];
      chunkPdf?: (bytes: Uint8Array, chunkSize?: number) => RagChunk[];
    };

    if (typeof mod.default === "function") {
      await mod.default();
    } else if (typeof mod.init === "function") {
      await mod.init();
    }

    cachedEngine = {
      async pdfToMarkdown(bytes: Uint8Array): Promise<string> {
        const fn = mod.pdfToMarkdown ?? mod.pdf_to_markdown;
        if (!fn) {
          throw new Error("paperpilot-wasm does not export pdfToMarkdown");
        }
        return fn(bytes);
      },
      async extractMetadata(bytes: Uint8Array): Promise<PdfMetadata> {
        const fn = mod.extractMetadata ?? mod.extract_metadata;
        if (!fn) {
          throw new Error("paperpilot-wasm does not export extractMetadata");
        }
        return fn(bytes);
      },
      async chunkPdf(bytes: Uint8Array, chunkSize = 1000): Promise<RagChunk[]> {
        const fn = mod.chunkPdf ?? mod.chunk_pdf;
        if (!fn) {
          throw new Error("paperpilot-wasm does not export chunkPdf");
        }
        return fn(bytes, chunkSize);
      }
    };

    return cachedEngine;
  } catch (err) {
    const message = err instanceof Error ? err.message : String(err);
    throw new Error(`Failed to initialize paperpilot-wasm: ${message}`);
  }
}
