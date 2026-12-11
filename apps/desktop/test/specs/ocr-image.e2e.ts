import { expect, $, $$ } from '@wdio/globals';

describe('OCR Image Desktop E2E Test', () => {
  it('should select ocr-image in operations panel and verify active state and inspector appearance', async () => {
    // 1. Verify operations panel visibility
    const operationsPanel = await $('[data-testid="operations-panel"]');
    await operationsPanel.waitForDisplayed({ timeout: 15000 });
    expect(await operationsPanel.isDisplayed()).toBe(true);

    // 2. Select "All" filter or search for "OCR Image" before locating tool
    const searchInput = await $('[data-testid="tool-search-input"]');
    if (await searchInput.isExisting()) {
      await searchInput.setValue('OCR Image');
    } else {
      const allFilter = await $('[data-testid="filter-all"]');
      if (await allFilter.isExisting()) {
        await allFilter.click();
      }
    }
    const toolBtn = await $(`#tool-btn-ocr-image`);
    await toolBtn.waitForExist({ timeout: 10000 });
    expect(await toolBtn.isExisting()).toBe(true);
    await toolBtn.scrollIntoView();
    await toolBtn.click();

    // 3. Verify tool active state & inspector appearance
    const runBtn = await $('[data-testid="run-operation-btn"]');
    await runBtn.waitForDisplayed({ timeout: 10000 });
    expect(await runBtn.isDisplayed()).toBe(true);

    const formatBadges = await $('[data-testid="tool-format-badges"]');
    if (await formatBadges.isExisting()) {
      expect(await formatBadges.isDisplayed()).toBe(true);
    }
  });
});
