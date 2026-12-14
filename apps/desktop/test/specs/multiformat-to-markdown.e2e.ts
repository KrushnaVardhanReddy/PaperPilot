import { expect, $, $$ } from '@wdio/globals';

describe('Multi-format To Markdown Desktop E2E Test', () => {
  it('should select pdf_to_markdown and verify DropZone/input accepts multi-format extensions', async () => {
    const operationsPanel = await $('[data-testid="operations-panel"]');
    await operationsPanel.waitForDisplayed({ timeout: 15000 });
    expect(await operationsPanel.isDisplayed()).toBe(true);

    const searchInput = await $('#tool-search-input');
    if (await searchInput.isExisting()) {
      await searchInput.setValue('pdf_to_markdown');
    } else {
      const allFilter = await $('button=All');
      if (await allFilter.isExisting()) {
        await allFilter.click();
      }
    }

    const toolBtn = await $('#tool-btn-pdf_to_markdown');
    await toolBtn.waitForExist({ timeout: 10000 });
    expect(await toolBtn.isExisting()).toBe(true);
    await toolBtn.scrollIntoView();
    await toolBtn.click();

    const runBtn = await $('[data-testid="run-operation-btn"]');
    await runBtn.waitForDisplayed({ timeout: 10000 });
    expect(await runBtn.isDisplayed()).toBe(true);

    const fileInputs = await $$('input[type="file"]');
    expect(fileInputs.length).toBeGreaterThan(0);
    const accepts: string[] = [];
    for (const el of fileInputs) {
      const attr = await el.getAttribute('accept');
      if (attr) accepts.push(attr);
    }
    const multiFormatAccept = accepts.find((a) => a.includes('.epub'));
    expect(multiFormatAccept).toBeDefined();
    for (const ext of ['.pdf', '.docx', '.pptx', '.xlsx', '.html', '.epub']) {
      expect(multiFormatAccept).toContain(ext);
    }
  });
});
