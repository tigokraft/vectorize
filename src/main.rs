use anyhow::{Context, Result};
use clap::Parser;
use mupdf::{Document, Matrix};
use std::path::PathBuf;

/// Extract SVG from each page of a PDF file
#[derive(Parser, Debug)]
#[command(author, version, about)]
struct Args {
    /// Input PDF file
    input: PathBuf,

    /// Output directory for SVG files (defaults to current directory)
    #[arg(short, long, default_value = ".")]
    output: PathBuf,

    /// Extract only this page number (1-based). Extracts all pages if omitted.
    #[arg(short, long)]
    page: Option<i32>,

    /// Scale factor applied to each page (default: 1.0)
    #[arg(short, long, default_value_t = 1.0)]
    scale: f32,
}

fn main() -> Result<()> {
    let args = Args::parse();

    let input_path = args.input.to_str().context("invalid input path")?;
    let doc = Document::open(input_path)
        .with_context(|| format!("failed to open '{input_path}'"))?;

    let page_count = doc.page_count().context("failed to get page count")?;
    if page_count == 0 {
        anyhow::bail!("PDF has no pages");
    }

    std::fs::create_dir_all(&args.output).context("failed to create output directory")?;

    let ctm = Matrix::new_scale(args.scale, args.scale);

    let pages: Vec<i32> = match args.page {
        Some(p) => {
            if p < 1 || p > page_count {
                anyhow::bail!("page {p} is out of range (PDF has {page_count} page(s))");
            }
            vec![p - 1] // convert 1-based to 0-based
        }
        None => (0..page_count).collect(),
    };

    let total = pages.len();
    for (i, page_idx) in pages.iter().enumerate() {
        let page = doc
            .load_page(*page_idx)
            .with_context(|| format!("failed to load page {}", page_idx + 1))?;

        let svg = page
            .to_svg(&ctm)
            .with_context(|| format!("failed to render page {} to SVG", page_idx + 1))?;

        let filename = format!("page_{:04}.svg", page_idx + 1);
        let out_path = args.output.join(&filename);
        std::fs::write(&out_path, &svg)
            .with_context(|| format!("failed to write '{}'", out_path.display()))?;

        println!("[{}/{}] {}", i + 1, total, out_path.display());
    }

    println!("Done. {} SVG file(s) written to '{}'.", total, args.output.display());
    Ok(())
}
