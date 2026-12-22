# Task Checklist — Spec 206: Live Download Breakdown Hover Popover

- [x] **T206.1**: Track `pypiDownloads` alongside `githubDownloads` and `npmDownloads` in `DownloadBadge.svelte` and `Navbar.svelte`.
- [x] **T206.2**: Store `pypiCount` in `sessionStorage` with backward-compatible fallback calculation for existing cache entries.
- [x] **T206.3**: Add hover/focus popover (`role="tooltip"`) showing Desktop & CLI (GitHub), Python packages (PyPI), and MCP package (npm).
- [x] **T206.4**: Verify with `cd apps/web && npm run check && npm run build` and live browser check.
- [x] **T206.5**: Commit and push (`193137cd`).
