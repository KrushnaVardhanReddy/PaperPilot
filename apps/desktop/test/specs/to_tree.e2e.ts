import { expect, $, $$ } from '@wdio/globals';

describe('Document to Tree Desktop E2E Test', () => {
  it('should select to_tree in operations panel and verify active state and inspector appearance', async () => {
    // 1. Verify operations panel visibility
    const operationsPanel = await $('[data-testid="operations-panel"]');
    await operationsPanel.waitForDisplayed({ timeout: 15000 });
    expect(await operationsPanel.isDisplayed()).toBe(true);

    // 2. Select tool in operations panel
    const allBtn = await $('#context-btn-all');
    if (await allBtn.isExisting()) {
      await allBtn.click();
    }
    const toolBtn = await $(`#tool-btn-to_tree`);
    await toolBtn.waitForExist({ timeout: 10000 });
    await toolBtn.scrollIntoView();
    await toolBtn.click();

    const paramEl = await $('#inspector-param-to_tree');
    await paramEl.waitForDisplayed({ timeout: 10000 });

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
