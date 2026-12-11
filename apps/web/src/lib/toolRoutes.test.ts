import test from 'node:test';
import assert from 'node:assert/strict';
import { resolveToolRoute, TOOL_ROUTES } from './toolRoutes.ts';

test('resolveToolRoute maps /tools/<slug> to WASM tool ID and SEO metadata', () => {
  const cases: Array<{ path: string; toolId: string }> = [
    { path: '/tools/merge-pdf', toolId: 'merge' },
    { path: '/tools/compress-pdf', toolId: 'compress' },
    { path: '/tools/sanitize-pdf', toolId: 'sanitize' },
    { path: '/tools/split-pdf', toolId: 'split' },
    { path: '/tools/pdf-to-markdown', toolId: 'to_markdown' },
  ];

  for (const { path, toolId } of cases) {
    const route = resolveToolRoute(path);
    assert.ok(route, `Expected route for ${path}`);
    assert.equal(route.toolId, toolId);
    assert.ok(route.title.length > 0, `Expected non-empty title for ${path}`);
    assert.ok(route.description.length > 0, `Expected non-empty description for ${path}`);
  }
});

test('resolveToolRoute handles trailing slashes and returns null for unknown routes', () => {
  const trailing = resolveToolRoute('/tools/merge-pdf/');
  assert.ok(trailing);
  assert.equal(trailing.toolId, 'merge');

  assert.equal(resolveToolRoute('/'), null);
  assert.equal(resolveToolRoute('/tools/'), null);
  assert.equal(resolveToolRoute('/tools/does-not-exist'), null);
  assert.equal(resolveToolRoute('/other/merge-pdf'), null);
});

test('TOOL_ROUTES exposes unique slugs with complete SEO metadata', () => {
  assert.ok(TOOL_ROUTES.length >= 5);
  const slugs = new Set<string>();
  for (const entry of TOOL_ROUTES) {
    assert.ok(entry.slug.length > 0);
    assert.ok(entry.toolId.length > 0);
    assert.ok(entry.title.length > 0);
    assert.ok(entry.description.length > 0);
    assert.equal(slugs.has(entry.slug), false, `Duplicate slug: ${entry.slug}`);
    slugs.add(entry.slug);
  }
});
