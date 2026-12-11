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
      default?: (moduleOrPath?: unknown) => Promise<void>;
      init?: (moduleOrPath?: unknown) => Promise<void>;
      WasmPdfEngine?: {
        extract_text(bytes: Uint8Array): string;
        pdf_info(bytes: Uint8Array): string;
      };
      pdf_to_markdown?: (bytes: Uint8Array) => string;
      pdfToMarkdown?: (bytes: Uint8Array) => string;
      extract_metadata?: (bytes: Uint8Array) => PdfMetadata;
      extractMetadata?: (bytes: Uint8Array) => PdfMetadata;
      chunk_pdf?: (bytes: Uint8Array, chunkSize?: number) => RagChunk[];
      chunkPdf?: (bytes: Uint8Array, chunkSize?: number) => RagChunk[];
    };

    // eslint-disable-next-line @typescript-eslint/no-var-requires
    const wasmBytes = require("../../../paperpilot-wasm/pkg/paperpilot_wasm_bg.wasm") as Uint8Array;

    if (typeof mod.default === "function") {
      await mod.default(wasmBytes);
    } else if (typeof mod.init === "function") {
      await mod.init(wasmBytes);
    }

    const engine = mod.WasmPdfEngine ?? null;

    cachedEngine = {
      async pdfToMarkdown(bytes: Uint8Array): Promise<string> {
        const fn = mod.pdfToMarkdown ?? mod.pdf_to_markdown;
        if (fn) return fn(bytes);
        if (engine) return engine.extract_text(bytes);
        throw new Error("paperpilot-wasm does not export pdfToMarkdown or WasmPdfEngine");
      },
      async extractMetadata(bytes: Uint8Array): Promise<PdfMetadata> {
        const fn = mod.extractMetadata ?? mod.extract_metadata;
        if (fn) return fn(bytes);
        if (engine) {
          const raw = JSON.parse(engine.pdf_info(bytes)) as {
            title?: string;
            author?: string;
            page_count?: number;
            pages?: number;
            created_at?: string;
            [key: string]: unknown;
          };
          return {
            ...raw,
            pages: raw.pages ?? raw.page_count ?? 0,
            createdAt: raw.createdAt as string | undefined ?? raw.created_at
          };
        }
        throw new Error("paperpilot-wasm does not export extractMetadata or WasmPdfEngine");
      },
      async chunkPdf(bytes: Uint8Array, chunkSize = 1000): Promise<RagChunk[]> {
        const fn = mod.chunkPdf ?? mod.chunk_pdf;
        if (fn) return fn(bytes, chunkSize);
        if (engine) {
          const text = engine.extract_text(bytes);
          const chunks: RagChunk[] = [];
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
