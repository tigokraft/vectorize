# pdf-to-svg

Converts PDF pages to SVG files using [MuPDF](https://mupdf.com/).

## Build

**Prerequisites:** Rust, VS 2022 build tools, [LLVM](https://llvm.org/releases/) (for `libclang.dll`)

```sh
cargo build --release
```

## Usage

```
pdf-to-svg [OPTIONS] <INPUT>
```

| Option | Description |
|---|---|
| `-o, --output <DIR>` | Output directory (default: current directory) |
| `-p, --page <NUM>` | Extract a single page, 1-based (default: all pages) |
| `-s, --scale <FLOAT>` | Scale factor (default: `1.0`) |

## Examples

```sh
# Convert all pages
pdf-to-svg document.pdf -o svgs/

# Convert page 2 only, at 2× scale
pdf-to-svg document.pdf -p 2 -s 2.0 -o svgs/
```

Output files are named `page_0001.svg`, `page_0002.svg`, etc.
