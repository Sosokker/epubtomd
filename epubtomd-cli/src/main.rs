use std::path::PathBuf;

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "epubtomd",
    version,
    about = "Convert EPUB ebooks to Markdown",
    long_about = "Extracts EPUB content into structured Markdown files with images."
)]
struct Cli {
    /// Path to the EPUB file
    epub_file: PathBuf,

    /// Output directory for markdown files [default: <epub_filename>_md/]
    output_dir: Option<PathBuf>,

    /// Output a single combined .md file instead of per-chapter files
    #[arg(short = 's', long)]
    single_file: bool,

    /// Skip image extraction, strip all image references
    #[arg(short = 'n', long)]
    no_images: bool,

    /// Generate a separate table-of-contents.md from the NCX
    #[arg(short = 't', long)]
    toc_file: bool,

    /// Disable YAML frontmatter in output files
    #[arg(long)]
    no_frontmatter: bool,

    /// Enable verbose logging
    #[arg(short = 'v', long)]
    verbose: bool,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    if cli.verbose {
        env_logger::Builder::new()
            .filter_level(log::LevelFilter::Info)
            .init();
    } else {
        env_logger::Builder::new()
            .filter_level(log::LevelFilter::Warn)
            .init();
    }

    if !cli.epub_file.exists() {
        anyhow::bail!("EPUB file not found: {}", cli.epub_file.display());
    }

    let output_dir = cli.output_dir.unwrap_or_else(|| {
        let stem = cli
            .epub_file
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("epub_output");
        PathBuf::from(format!("{}_md", stem))
    });

    let options = epubtomd_core::ConvertOptions {
        single_file: cli.single_file,
        no_images: cli.no_images,
        toc_file: cli.toc_file,
        no_frontmatter: cli.no_frontmatter,
    };

    if !cli.verbose {
        eprintln!("Reading EPUB: {}", cli.epub_file.display());
    }
    log::info!("Converting: {}", cli.epub_file.display());
    log::info!("Output dir: {}", output_dir.display());

    epubtomd_core::convert(&cli.epub_file, &output_dir, &options)?;

    if !options.no_images {
        if !cli.verbose {
            eprintln!("Extracting images...");
        }
        log::info!("Extracting images...");
        let img_count =
            epubtomd_core::extract_images_after_conversion(&cli.epub_file, &output_dir)?;
        log::info!("Extracted {} images", img_count);
    }

    log::info!("Done! Output: {}", output_dir.display());
    eprintln!("Done! Output: {}", output_dir.display());

    Ok(())
}
