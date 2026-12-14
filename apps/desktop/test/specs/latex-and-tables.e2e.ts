import { expect, $ } from '@wdio/globals';

async function selectTool(toolId: string) {
  const backBtn = await $('#btn-back-tools');
  if (await backBtn.isDisplayed()) {
    await backBtn.click();
  }

  const searchInput = await $('#tool-search-input');
  if (await searchInput.isExisting()) {
    await searchInput.clearValue();
    await searchInput.setValue(toolId);
  } else {
    const allFilter = await $('button=All');
    if (await allFilter.isExisting()) {
      await allFilter.click();
    }
  }

  const toolBtn = await $(`#tool-btn-${toolId}`);
  await toolBtn.waitForExist({ timeout: 10000 });
  expect(await toolBtn.isExisting()).toBe(true);
  await toolBtn.scrollIntoView();
  await toolBtn.click();

  const runBtn = await $('[data-testid="run-operation-btn"]');
  await runBtn.waitForDisplayed({ timeout: 10000 });
  expect(await runBtn.isDisplayed()).toBe(true);
}

describe('LaTeX & Complex Tables Desktop E2E Test', () => {
  it('should verify pdf_to_markdown and extract_tables are selectable in the Desktop Operations Panel', async () => {
    const operationsPanel = await $('[data-testid="operations-panel"]');
    await operationsPanel.waitForDisplayed({ timeout: 15000 });
    expect(await operationsPanel.isDisplayed()).toBe(true);

    await selectTool('pdf_to_markdown');
    await selectTool('pdf_extract_tables');
  });
});
