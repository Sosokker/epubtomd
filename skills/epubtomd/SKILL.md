# epubtomd

## Description
Convert EPUB ebooks to structured Markdown files with extracted images.

## Usage
```bash
epubtomd <EPUB_FILE> [OUTPUT_DIR] [OPTIONS]
```

## Options
- `-s, --single-file` — Output a single combined .md file instead of per-chapter files
- `-n, --no-images` — Skip image extraction, strip all image references
- `-t, --toc-file` — Generate a separate table-of-contents.md from EPUB TOC
- `--no-frontmatter` — Disable YAML metadata frontmatter in output
- `-v, --verbose` — Enable verbose logging

## Examples
```bash
# Basic conversion
epubtomd book.epub

# Single file, no images
epubtomd book.epub ./output -s -n

# With TOC and verbose output
epubtomd book.epub -t -v
```

## Output
Per-chapter markdown files with YAML frontmatter, plus an `images/` directory with all extracted images.
