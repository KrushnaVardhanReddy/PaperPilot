# paperpilot-cli

Command-line interface for PaperPilot's deterministic PDF and document processing engine.

## Split-Pages Markdown Output (`--split-pages`)

Both `pdf-to-markdown` and `convert --format md` (or `--format markdown`) support `--split-pages` to write per-page Markdown files (`page_001.md`, `page_002.md`, ...) instead of a single combined `.md` file:

```bash
paperpilot-cli pdf-to-markdown --input document.pdf --output out_dir/ --split-pages
paperpilot-cli convert --format md --input document.pdf --output out.md --split-pages
paperpilot-cli convert --format md --input document.pdf --split-pages
```

### Output Directory Resolution

When `--split-pages` is enabled:

1. **Omitted `--output`** (available on `convert`): writes `page_001.md`, `page_002.md`, ... into `<input_stem>_pages/` in the current directory (or `output_pages/` if the input has no stem).
2. **Directory path or path without extension** (e.g. `out_dir/` or `out_dir`): writes `page_001.md`, `page_002.md`, ... directly inside that directory (creating it if needed). Note: nonexistent directory paths containing a dot (e.g. `out.v1/`) are treated as filenames unless they already exist as a directory.
3. **File path with extension** (e.g. `out.md`): writes `page_001.md`, `page_002.md`, ... into `<parent>/<stem>_pages/` (e.g. `out_pages/page_001.md`).
