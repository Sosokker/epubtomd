# epubtomd

Convert EPUB ebooks to structured Markdown with extracted images.

## Installation

```bash
cargo install --path .
```

Requires Rust 1.80+.

## Usage

```bash
epubtomd book.epub                    # per-chapter .md files + images/
epubtomd book.epub ./output           # custom output directory
epubtomd book.epub -s                 # single combined book.md
epubtomd book.epub -s -n              # single file, no images
epubtomd book.epub -t                 # with table of contents
epubtomd book.epub -n                 # skip image extraction
epubtomd book.epub --no-frontmatter   # disable YAML frontmatter
epubtomd book.epub -v                 # verbose logging
```

## Options

| Flag | Description |
|------|-------------|
| `-s`, `--single-file` | Output a single combined `book.md` |
| `-n`, `--no-images` | Skip image extraction, strip all `![]()` references |
| `-t`, `--toc-file` | Generate `toc.md` from NCX (EPUB2) or nav (EPUB3) |
| `--no-frontmatter` | Disable YAML metadata frontmatter in output files |
| `-v`, `--verbose` | Verbose logging output |
| `-h`, `--help` | Print help |
| `-V`, `--version` | Print version |

## Output structure

```
book_md/
├── 01_Cover.md
├── 02_Preface.md
├── 03_Chapter_One.md
├── 04_Chapter_Two.md
├── ...
├── 00_Table_of_Contents.md      (with --toc-file)
├── toc.md                        (with --toc-file)
└── images/
    ├── cover.png
    ├── figure_1.png
    └── ...
```

## Features

- **Parallel chapter conversion** — uses rayon for CPU-bound HTML→Markdown
- **EPUB2 + EPUB3 support** — NCX and nav.xhtml table of contents
- **YAML frontmatter** — preserves book metadata in output files
- **Image extraction** — lossless raw byte copy, collision-safe deduplication
- **Encoding detection** — UTF-8, Windows-1252, ISO-8859-2 fallback chain
- **Malformed HTML tolerant** — uses html5ever via htmd for real-world EPUBs
- **Path traversal safe** — rejects zip entries with `..` segments
- **Per-chapter or single-file** output modes

## Requirements

- Rust 1.80+
- macOS, Linux, Windows

## License

MIT
