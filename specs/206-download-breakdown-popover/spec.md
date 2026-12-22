# Spec 206: Live Download Breakdown Hover Popover

## Status
- **Status**: Completed (`193137cd`)
- **Area**: `apps/web/src/components/Navbar.svelte`, `apps/web/src/components/DownloadBadge.svelte`

## Goal
Display a transparent, live breakdown of ecosystem downloads on hover/focus over the **Download Desktop** CTA button and **Downloads** badge so visitors clearly see the total combines GitHub Desktop/CLI releases, PyPI packages, and npm installs.

## Requirements
- **FR-206.1**: Track `githubDownloads`, `pypiDownloads`, and `npmDownloads` alongside `downloadCount` in both `Navbar.svelte` and `DownloadBadge.svelte`.
- **FR-206.2**: Persist `pypiCount` in the 15-minute `sessionStorage` cache entry, with fallback `Math.max(0, parsed.count - githubDownloads - npmDownloads)` for legacy cached entries.
- **FR-206.3**: Render an accessible hover/focus popover (`role="tooltip"`) listing Desktop & CLI (GitHub), Python packages (PyPI), and MCP package (npm).

## Verification
- Verified live on `http://localhost:5173/?tool=merge` (GitHub, PyPI, and npm counts all populated accurately).
- `cd apps/web && npm run check && npm run build`: exit code `0`.
