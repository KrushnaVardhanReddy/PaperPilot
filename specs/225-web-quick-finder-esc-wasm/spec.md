# Spec 225: Web Quick Finder `Esc` Close & WASM-First Ordering

## Goal
1. Ensure pressing `Escape` (or clicking the backdrop / `ESC` badge) closes `ToolQuickFinderModal.svelte` even when the parent only binds `isOpen`.
2. Sort `filteredTools` so WASM/web-runnable tools (`runtime !== 'desktop'`) appear before `desktop`-only tools in both the default list and search results.

## Acceptance Criteria
- `Escape` closes the modal (`isOpen = false` and `onClose?.()`).
- WASM tools appear before `DESKTOP` tools in `ToolQuickFinderModal.svelte`.
- Local AI review passes with no critical/high-impact findings.
