declare module "paperpilot-wasm" {
  export default function init(): Promise<void>;
  export function pdfToMarkdown(bytes: Uint8Array): string;
  export function extractMetadata(bytes: Uint8Array): {
    title?: string;
    author?: string;
    pages: number;
    createdAt?: string;
    [key: string]: unknown;
  };
  export function chunkPdf(
    bytes: Uint8Array,
    chunkSize?: number
  ): Array<{
    index: number;
    page?: number;
    text: string;
    tokenCount?: number;
  }>;
}
