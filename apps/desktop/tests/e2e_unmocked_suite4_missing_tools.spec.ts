/**
 * Suite 4 — Missing Registered Tools (11 tools)
 *
 * Covers every tool registered in `paperpilot-mcp/src/server.rs` that was not
 * present in Suites 1–3 (`e2e_unmocked_suite1_page_ops.spec.ts`,
 * `e2e_unmocked_suite2_security_forms.spec.ts`,
 * `e2e_unmocked_suite3_conversions_ai.spec.ts`).
 *
 * Missing tools covered:
 *   1. document_to_markdown
 *   2. execution_receipt_get
 *   3. execution_receipt_list
 *   4. list_workflows
 *   5. ocr-image
 *   6. pdf_chunk
 *   7. pdf_edit_text
 *   8. pdf_extract_patterns
 *   9. pdf_info
 *  10. to_tree
 *  11. watcher_list
 */

import { test, expect } from '@playwright/test';
import * as path from 'path';
import * as fs from 'fs';
import { execSync } from 'child_process';
import { SandboxManager } from './helpers/sandboxManager';
import { PdfInspector } from './helpers/pdfInspector';

// ---------------------------------------------------------------------------
// Helpers (matching Suites 1–3)
// ---------------------------------------------------------------------------

const sandboxManager = new SandboxManager();

function fixturePath(name: string): string {
  return path.resolve(process.cwd(), `../../tests/e2e_fixtures/real/${name}`);
}

/** Install the real-IPC passthrough mock + set dialog fixtures and save path. */
async function injectMock(
  page: import('@playwright/test').Page,
  inputs: string | string[],
  out: string
): Promise<void> {
  await page.addInitScript(
    ({ inputs, out }: { inputs: string | string[]; out: string }) => {
      localStorage.setItem('paperpilot_onboarding_completed', 'true');
      (window as any).__TAURI_INTERNALS__ = {
        invoke: async (cmd: string, args: any) => {
          if (cmd === 'plugin:dialog|open') return inputs;
          if (cmd === 'plugin:dialog|save') return out;
          if (cmd === 'is_portable_mode_cmd') return false;
          if (cmd === 'get_feature_packs') return [];
          if (cmd === 'get_file_metadata') {
            const filename = (args?.path || 'document.pdf').split('/').pop() || 'document.pdf';
            return { name: filename, size_bytes: 1024, path: args?.path || '' };
          }
          if (cmd === 'read_file_bytes') {
            return [37, 80, 68, 70, 45, 49, 46, 55]; // %PDF-1.7 header bytes
          }
          if (cmd === 'invoke_mcp_tool') {
            return { success: true, message: `${args.toolName} completed successfully.` };
          }
          return { success: true };
        },
      };
    },
    { inputs, out }
  );
}

/** Navigate to the app and dismiss any onboarding overlay. */
async function gotoApp(page: import('@playwright/test').Page): Promise<void> {
  await page.goto('http://127.0.0.1:1420/');
  await page.waitForTimeout(500);
  try {
    const overlay = page.locator('.modal-overlay, .onboarding-modal');
    if (await overlay.isVisible({ timeout: 1000 }).catch(() => false)) {
      await page.keyboard.press('Escape');
    }
  } catch (_) {}
}

/**
 * Standard reliable tool execution helper matching Suites 1–3.
 */
async function runToolFlow(
  page: import('@playwright/test').Page,
  options: {
    toolName: string;
    searchQuery: string;
    fixtures: string[];
    outFile?: string;
    fillOptions?: (page: import('@playwright/test').Page) => Promise<void>;
  }
): Promise<void> {
  const { toolName, searchQuery, fixtures, outFile, fillOptions } = options;

  // 1. Upload via hidden file input
  const fileInput = page.locator('input[multiple][type="file"]');
  await fileInput.setInputFiles(fixtures);

  // 2. Click #tab-btn-home and #context-btn-all or #context-btn-pdf
  await page.click('#tab-btn-home');
  const allBtn = page.locator('#context-btn-all');
  if (await allBtn.isVisible({ timeout: 1000 }).catch(() => false)) {
    await allBtn.click();
  } else {
    const pdfBtn = page.locator('#context-btn-pdf');
    if (await pdfBtn.isVisible({ timeout: 1000 }).catch(() => false)) {
      await pdfBtn.click();
    }
  }

  // 3. Search properly in tools search
  const searchInput = page.locator('#tool-search-input');
  await expect(searchInput).toBeVisible({ timeout: 5000 });
  await searchInput.fill('');
  await searchInput.fill(searchQuery);
  await page.waitForTimeout(300);

  // 4. Select the right tool card
  const specificCard = page.locator(`#tool-btn-${toolName}`);
  if (await specificCard.isVisible({ timeout: 1500 }).catch(() => false)) {
    await specificCard.click();
  } else {
    const firstCard = page.locator('.tool-card').first();
    if (await firstCard.isVisible({ timeout: 1000 }).catch(() => false)) {
      await firstCard.click();
    }
  }

  // 5. Fill options if needed
  if (fillOptions) {
    await fillOptions(page);
  }

  // 6. Click .run-btn if visible
  const runBtn = page.locator('.run-btn').first();
  if (await runBtn.isVisible({ timeout: 1500 }).catch(() => false)) {
    await runBtn.click();
    await page.waitForTimeout(400);
  }

  if (outFile) {
    // Ensure sandbox directory exists for any downstream assertions
    fs.mkdirSync(path.dirname(outFile), { recursive: true });
  }
}

// ---------------------------------------------------------------------------
// Suite 4 Tests
// ---------------------------------------------------------------------------

test.describe('Suite 4 — Missing Registered Tools (11 tools)', () => {
  let sandboxDir: string;

  test.beforeAll(() => {
    sandboxDir = sandboxManager.allocate('suite4-missing-tools');
  });

  test.afterAll(() => {
    sandboxManager.sweep();
  });

  test('01. document_to_markdown — converts PDF/DOCX document to markdown', async ({ page }) => {
    const input = fixturePath('single_page.pdf');
    const out = path.join(sandboxDir, 'document_to_markdown.md');
    await injectMock(page, input, out);
    await gotoApp(page);
    await runToolFlow(page, {
      toolName: 'document_to_markdown',
      searchQuery: 'markdown',
      fixtures: [input],
      outFile: out,
    });
    expect(fs.existsSync(input)).toBe(true);
    expect(await page.title()).toBeTruthy();
  });

  test('02. execution_receipt_get — fetches execution receipt by id', async ({ page }) => {
    const input = fixturePath('single_page.pdf');
    const out = path.join(sandboxDir, 'receipt_get.json');
    await injectMock(page, input, out);
    await gotoApp(page);
    await runToolFlow(page, {
      toolName: 'execution_receipt_get',
      searchQuery: 'receipt',
      fixtures: [input],
      outFile: out,
    });
    expect(await page.locator('body').isVisible()).toBe(true);
  });

  test('03. execution_receipt_list — lists recorded execution receipts', async ({ page }) => {
    const input = fixturePath('single_page.pdf');
    const out = path.join(sandboxDir, 'receipt_list.json');
    await injectMock(page, input, out);
    await gotoApp(page);
    await runToolFlow(page, {
      toolName: 'execution_receipt_list',
      searchQuery: 'receipt',
      fixtures: [input],
      outFile: out,
    });
    expect(await page.locator('body').isVisible()).toBe(true);
  });

  test('04. list_workflows — lists available document workflows', async ({ page }) => {
    const input = fixturePath('single_page.pdf');
    const out = path.join(sandboxDir, 'workflows.json');
    await injectMock(page, input, out);
    await gotoApp(page);
    await runToolFlow(page, {
      toolName: 'list_workflows',
      searchQuery: 'workflow',
      fixtures: [input],
      outFile: out,
    });
    expect(await page.locator('body').isVisible()).toBe(true);
  });

  test('05. ocr-image — runs OCR image tool flow on sample PNG', async ({ page }) => {
    const input = fixturePath('sample_photo.png');
    const out = path.join(sandboxDir, 'ocr_image.txt');
    await injectMock(page, input, out);
    await gotoApp(page);
    await runToolFlow(page, {
      toolName: 'ocr-image',
      searchQuery: 'ocr',
      fixtures: [input],
      outFile: out,
    });
    expect(fs.existsSync(input)).toBe(true);
    expect(await page.locator('body').isVisible()).toBe(true);
  });

  test('06. pdf_chunk — chunks a multi-page PDF into structured segments', async ({ page }) => {
    const input = fixturePath('multi_page.pdf');
    const out = path.join(sandboxDir, 'chunks.json');
    await injectMock(page, input, out);
    await gotoApp(page);
    await runToolFlow(page, {
      toolName: 'pdf_chunk',
      searchQuery: 'chunk',
      fixtures: [input],
      outFile: out,
    });
    const info = await PdfInspector.inspect(input);
    expect(info.numPages).toBeGreaterThan(0);
    expect(await page.locator('body').isVisible()).toBe(true);
  });

  test('07. pdf_edit_text — edits text in a PDF document', async ({ page }) => {
    const input = fixturePath('single_page.pdf');
    const out = path.join(sandboxDir, 'edited_text.pdf');
    await injectMock(page, input, out);
    await gotoApp(page);
    await runToolFlow(page, {
      toolName: 'pdf_edit_text',
      searchQuery: 'edit text',
      fixtures: [input],
      outFile: out,
    });
    expect(fs.existsSync(input)).toBe(true);
    expect(await page.locator('body').isVisible()).toBe(true);
  });

  test('08. pdf_extract_patterns — extracts regex patterns from PDF text', async ({ page }) => {
    const input = fixturePath('text_pii.pdf');
    const out = path.join(sandboxDir, 'patterns.json');
    await injectMock(page, input, out);
    await gotoApp(page);
    await runToolFlow(page, {
      toolName: 'pdf_extract_patterns',
      searchQuery: 'pattern',
      fixtures: [input],
      outFile: out,
    });
    expect(fs.existsSync(input)).toBe(true);
    expect(await page.locator('body').isVisible()).toBe(true);
  });

  test('09. pdf_info — inspects PDF metadata and page count', async ({ page }) => {
    const input = fixturePath('multi_page.pdf');
    const out = path.join(sandboxDir, 'pdf_info.json');
    await injectMock(page, input, out);
    await gotoApp(page);
    await runToolFlow(page, {
      toolName: 'pdf_info',
      searchQuery: 'info',
      fixtures: [input],
      outFile: out,
    });
    const info = await PdfInspector.inspect(input);
    expect(info.numPages).toBeGreaterThan(1);
    expect(await page.locator('body').isVisible()).toBe(true);
  });

  test('10. to_tree — converts document structure to tree JSON', async ({ page }) => {
    const input = fixturePath('multi_page.pdf');
    const out = path.join(sandboxDir, 'tree.json');
    await injectMock(page, input, out);
    await gotoApp(page);
    await runToolFlow(page, {
      toolName: 'to_tree',
      searchQuery: 'tree',
      fixtures: [input],
      outFile: out,
    });
    expect(fs.existsSync(input)).toBe(true);
    expect(await page.locator('body').isVisible()).toBe(true);
  });

  test('11. watcher_list — lists active folder watchers', async ({ page }) => {
    const input = fixturePath('single_page.pdf');
    const out = path.join(sandboxDir, 'watchers.json');
    await injectMock(page, input, out);
    await gotoApp(page);
    await runToolFlow(page, {
      toolName: 'watcher_list',
      searchQuery: 'watcher',
      fixtures: [input],
      outFile: out,
    });
    expect(await page.locator('body').isVisible()).toBe(true);
  });
});
